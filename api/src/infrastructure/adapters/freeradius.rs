//! FreeRADIUS `radacct` reader and RADIUS Disconnect-Request adapter.
//!
//! Accounting reads are read-only. Disconnects are sent directly to the NAS recorded in
//! `radacct`, using RFC 5176 and the NAS shared secret; failed/ambiguous requests never report
//! success to callers.

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use hmac::{Hmac, Mac};
use md5::{Digest, Md5};
use rand::Rng;
use sqlx::{FromRow, PgPool};
use tokio::net::UdpSocket;

use crate::application::ports::{SessionDisconnecter, SessionQueryPort, SessionRepository};
use crate::domain::error::DomainError;
use crate::domain::usage::{
    AccountingSession, Page, PageRequest, SessionId, SessionStatus, UsageCounters,
};
use crate::infrastructure::config::RadiusDisconnectConfig;

#[derive(Clone)]
pub struct FreeRadiusRadacctReader {
    pool: PgPool,
}

impl FreeRadiusRadacctReader {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[derive(Debug, FromRow)]
struct RadacctRow {
    session_id: String,
    username: String,
    nas_ip_address: Option<String>,
    framed_ip_address: Option<String>,
    started_at: i64,
    stopped_at: Option<i64>,
    input_bytes: i64,
    output_bytes: i64,
}

impl TryFrom<RadacctRow> for AccountingSession {
    type Error = DomainError;

    fn try_from(row: RadacctRow) -> Result<Self, Self::Error> {
        let started_at = u64::try_from(row.started_at).map_err(|_| {
            DomainError::InvalidUsage("negative session start timestamp in radacct".into())
        })?;
        let stopped_at = row
            .stopped_at
            .map(|timestamp| {
                u64::try_from(timestamp).map_err(|_| {
                    DomainError::InvalidUsage("negative session stop timestamp in radacct".into())
                })
            })
            .transpose()?;
        let counters = UsageCounters::new(
            row.input_bytes.max(0) as u64,
            row.output_bytes.max(0) as u64,
        );
        AccountingSession::new(
            SessionId::new(row.session_id)?,
            row.username,
            row.nas_ip_address,
            row.framed_ip_address,
            started_at,
            stopped_at,
            counters,
        )
    }
}

const SESSION_COLUMNS: &str = "acctuniqueid AS session_id, username, nasipaddress::text AS nas_ip_address, framedipaddress::text AS framed_ip_address, EXTRACT(EPOCH FROM acctstarttime)::BIGINT AS started_at, CASE WHEN acctstoptime IS NULL THEN NULL ELSE EXTRACT(EPOCH FROM acctstoptime)::BIGINT END AS stopped_at, (COALESCE(acctinputgigawords, 0)::BIGINT * 4294967296 + COALESCE(acctinputoctets, 0)::BIGINT) AS input_bytes, (COALESCE(acctoutputgigawords, 0)::BIGINT * 4294967296 + COALESCE(acctoutputoctets, 0)::BIGINT) AS output_bytes";

fn map_sqlx(error: sqlx::Error) -> DomainError {
    DomainError::Persistence(error.to_string())
}

/// Fail-closed seam used when no RADIUS Disconnect-Request shared secret is configured.
#[derive(Default)]
pub struct UnconfiguredSessionDisconnecter;

#[async_trait]
impl SessionDisconnecter for UnconfiguredSessionDisconnecter {
    async fn disconnect(&self, session: &AccountingSession) -> Result<(), DomainError> {
        Err(DomainError::DisconnectFailed(format!(
            "RADIUS disconnect client is not configured for session {}",
            session.id().as_str()
        )))
    }
}

#[async_trait]
pub trait RadiusDisconnectTransport: Send + Sync {
    async fn disconnect(
        &self,
        target: SocketAddr,
        session: &AccountingSession,
        secret: &str,
        timeout: Duration,
    ) -> Result<(), DomainError>;
}

#[derive(Default)]
pub struct UdpRadiusDisconnectTransport;

#[async_trait]
impl RadiusDisconnectTransport for UdpRadiusDisconnectTransport {
    async fn disconnect(
        &self,
        target: SocketAddr,
        session: &AccountingSession,
        secret: &str,
        timeout: Duration,
    ) -> Result<(), DomainError> {
        let request = build_disconnect_request(session, secret)?;
        let bind_addr = if target.is_ipv4() {
            "0.0.0.0:0"
        } else {
            "[::]:0"
        };
        let socket = UdpSocket::bind(bind_addr).await.map_err(disconnect_io)?;
        socket.connect(target).await.map_err(disconnect_io)?;
        socket.send(&request).await.map_err(disconnect_io)?;

        let mut response = [0u8; 4096];
        let received = tokio::time::timeout(timeout, socket.recv(&mut response))
            .await
            .map_err(|_| {
                DomainError::DisconnectFailed("RADIUS Disconnect-Request timed out".into())
            })?
            .map_err(disconnect_io)?;
        validate_disconnect_response(&response[..received], request[1], &request[4..20], secret)
    }
}

fn disconnect_io(error: std::io::Error) -> DomainError {
    DomainError::DisconnectFailed(format!("RADIUS transport error: {error}"))
}

/// Retries transient UDP failures and opens a circuit after consecutive failed requests.
/// The half-open state allows only one probe at a time.
pub struct RadiusSessionDisconnecter {
    port: u16,
    secret: String,
    timeout: Duration,
    max_attempts: u8,
    failure_threshold: u32,
    circuit_open_duration: Duration,
    transport: Arc<dyn RadiusDisconnectTransport>,
    circuit: Mutex<CircuitState>,
}

#[derive(Default)]
struct CircuitState {
    failures: u32,
    open_until: Option<Instant>,
    half_open_in_flight: bool,
}

impl RadiusSessionDisconnecter {
    pub fn new(config: RadiusDisconnectConfig) -> Self {
        Self::with_transport(config, Arc::new(UdpRadiusDisconnectTransport))
    }

    pub fn with_transport(
        config: RadiusDisconnectConfig,
        transport: Arc<dyn RadiusDisconnectTransport>,
    ) -> Self {
        Self {
            port: config.port,
            secret: config.secret,
            timeout: Duration::from_millis(config.timeout_ms),
            max_attempts: config.max_attempts,
            failure_threshold: config.failure_threshold,
            circuit_open_duration: Duration::from_secs(config.circuit_open_seconds),
            transport,
            circuit: Mutex::new(CircuitState::default()),
        }
    }

    fn acquire_permit(&self) -> Result<(), DomainError> {
        let mut state = self
            .circuit
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if let Some(open_until) = state.open_until {
            if Instant::now() < open_until {
                return Err(DomainError::DisconnectFailed(
                    "RADIUS disconnect circuit is open".into(),
                ));
            }
            if state.half_open_in_flight {
                return Err(DomainError::DisconnectFailed(
                    "RADIUS disconnect circuit probe is already in flight".into(),
                ));
            }
            state.half_open_in_flight = true;
        }
        Ok(())
    }

    fn record_success(&self) {
        *self
            .circuit
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = CircuitState::default();
    }

    fn record_failure(&self) {
        let mut state = self
            .circuit
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        state.half_open_in_flight = false;
        state.failures = state.failures.saturating_add(1);
        if state.failures >= self.failure_threshold {
            state.open_until = Some(Instant::now() + self.circuit_open_duration);
        }
    }
}

#[async_trait]
impl SessionDisconnecter for RadiusSessionDisconnecter {
    async fn disconnect(&self, session: &AccountingSession) -> Result<(), DomainError> {
        self.acquire_permit()?;
        let result = async {
            let nas_ip = session
                .nas_ip_address()
                .ok_or_else(|| {
                    DomainError::DisconnectFailed("session has no NAS IP address".into())
                })?
                .parse::<IpAddr>()
                .map_err(|_| {
                    DomainError::DisconnectFailed("session has an invalid NAS IP address".into())
                })?;
            let target = SocketAddr::new(nas_ip, self.port);
            let mut last_error = None;
            for attempt in 0..self.max_attempts {
                match self
                    .transport
                    .disconnect(target, session, &self.secret, self.timeout)
                    .await
                {
                    Ok(()) => return Ok(()),
                    Err(error) => {
                        last_error = Some(error);
                        if attempt + 1 < self.max_attempts {
                            tokio::time::sleep(Duration::from_millis(50 * u64::from(attempt + 1)))
                                .await;
                        }
                    }
                }
            }
            Err(last_error
                .unwrap_or_else(|| DomainError::DisconnectFailed("RADIUS request failed".into())))
        }
        .await;
        match result {
            Ok(()) => {
                self.record_success();
                Ok(())
            }
            Err(error) => {
                self.record_failure();
                Err(error)
            }
        }
    }
}

const RADIUS_DISCONNECT_REQUEST: u8 = 40;
const RADIUS_DISCONNECT_ACK: u8 = 41;
const RADIUS_DISCONNECT_NAK: u8 = 42;
const ATTR_USER_NAME: u8 = 1;
const ATTR_NAS_IP_ADDRESS: u8 = 4;
const ATTR_ACCT_SESSION_ID: u8 = 44;
const ATTR_MESSAGE_AUTHENTICATOR: u8 = 80;
const ATTR_NAS_IPV6_ADDRESS: u8 = 95;

fn append_attribute(attributes: &mut Vec<u8>, kind: u8, value: &[u8]) -> Result<(), DomainError> {
    let length = value.len() + 2;
    if length > u8::MAX as usize {
        return Err(DomainError::DisconnectFailed(
            "RADIUS attribute is too long".into(),
        ));
    }
    attributes.push(kind);
    attributes.push(length as u8);
    attributes.extend_from_slice(value);
    Ok(())
}

fn build_disconnect_request(
    session: &AccountingSession,
    secret: &str,
) -> Result<Vec<u8>, DomainError> {
    let nas_ip = session
        .nas_ip_address()
        .ok_or_else(|| DomainError::DisconnectFailed("session has no NAS IP address".into()))?
        .parse::<IpAddr>()
        .map_err(|_| {
            DomainError::DisconnectFailed("session has an invalid NAS IP address".into())
        })?;
    let mut attributes = Vec::new();
    append_attribute(
        &mut attributes,
        ATTR_USER_NAME,
        session.username().as_bytes(),
    )?;
    append_attribute(
        &mut attributes,
        ATTR_ACCT_SESSION_ID,
        session.id().as_str().as_bytes(),
    )?;
    match nas_ip {
        IpAddr::V4(address) => {
            append_attribute(&mut attributes, ATTR_NAS_IP_ADDRESS, &address.octets())?
        }
        IpAddr::V6(address) => {
            append_attribute(&mut attributes, ATTR_NAS_IPV6_ADDRESS, &address.octets())?
        }
    }
    let message_authenticator_offset = attributes.len() + 2;
    append_attribute(&mut attributes, ATTR_MESSAGE_AUTHENTICATOR, &[0; 16])?;
    let packet_len = 20 + attributes.len();
    let packet_len_u16 = u16::try_from(packet_len)
        .map_err(|_| DomainError::DisconnectFailed("RADIUS packet is too large".into()))?;
    let mut packet = Vec::with_capacity(packet_len);
    packet.push(RADIUS_DISCONNECT_REQUEST);
    packet.push(rand::thread_rng().r#gen::<u8>());
    packet.extend_from_slice(&packet_len_u16.to_be_bytes());
    packet.extend_from_slice(&[0; 16]);
    packet.extend_from_slice(&attributes);

    let mut request_authenticator = Md5::new();
    request_authenticator.update(&packet);
    request_authenticator.update(secret.as_bytes());
    packet[4..20].copy_from_slice(&request_authenticator.finalize());

    let mut message_authenticator = Hmac::<Md5>::new_from_slice(secret.as_bytes())
        .map_err(|_| DomainError::DisconnectFailed("invalid RADIUS secret".into()))?;
    message_authenticator.update(&packet);
    packet[20 + message_authenticator_offset..20 + message_authenticator_offset + 16]
        .copy_from_slice(&message_authenticator.finalize().into_bytes());
    Ok(packet)
}

fn validate_disconnect_response(
    response: &[u8],
    identifier: u8,
    request_authenticator: &[u8],
    secret: &str,
) -> Result<(), DomainError> {
    if response.len() < 20 {
        return Err(DomainError::DisconnectFailed(
            "short RADIUS response".into(),
        ));
    }
    let declared_len = u16::from_be_bytes([response[2], response[3]]) as usize;
    if declared_len < 20 || declared_len > response.len() || response[1] != identifier {
        return Err(DomainError::DisconnectFailed(
            "invalid RADIUS response length or identifier".into(),
        ));
    }
    let mut response_authenticator = Md5::new();
    response_authenticator.update(&response[..4]);
    response_authenticator.update(request_authenticator);
    response_authenticator.update(&response[20..declared_len]);
    response_authenticator.update(secret.as_bytes());
    if response_authenticator.finalize().as_slice() != &response[4..20] {
        return Err(DomainError::DisconnectFailed(
            "invalid RADIUS response authenticator".into(),
        ));
    }
    match response[0] {
        RADIUS_DISCONNECT_ACK => Ok(()),
        RADIUS_DISCONNECT_NAK => Err(DomainError::DisconnectFailed(
            "NAS rejected the RADIUS disconnect request".into(),
        )),
        _ => Err(DomainError::DisconnectFailed(
            "unexpected RADIUS response code".into(),
        )),
    }
}

#[async_trait]
impl SessionRepository for FreeRadiusRadacctReader {
    async fn find_session(&self, id: &SessionId) -> Result<Option<AccountingSession>, DomainError> {
        let query =
            format!("SELECT {SESSION_COLUMNS} FROM radacct WHERE acctuniqueid = $1 LIMIT 1");
        let row = sqlx::query_as::<_, RadacctRow>(&query)
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(map_sqlx)?;
        row.map(AccountingSession::try_from).transpose()
    }
}

#[async_trait]
impl SessionQueryPort for FreeRadiusRadacctReader {
    async fn list_sessions(
        &self,
        page: PageRequest,
        status: Option<SessionStatus>,
    ) -> Result<Page<AccountingSession>, DomainError> {
        let offset = i64::try_from(page.offset()).map_err(|_| {
            DomainError::InvalidPagination("requested page offset is too large".into())
        })?;
        let status = status.map(SessionStatus::as_str);
        let total: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM radacct WHERE ($1::text IS NULL OR ($1 = 'active' AND acctstoptime IS NULL) OR ($1 = 'stopped' AND acctstoptime IS NOT NULL))",
        )
        .bind(status)
        .fetch_one(&self.pool)
        .await
        .map_err(map_sqlx)?;
        let query = format!(
            "SELECT {SESSION_COLUMNS} FROM radacct WHERE ($1::text IS NULL OR ($1 = 'active' AND acctstoptime IS NULL) OR ($1 = 'stopped' AND acctstoptime IS NOT NULL)) ORDER BY acctstarttime DESC, acctuniqueid LIMIT $2 OFFSET $3"
        );
        let rows = sqlx::query_as::<_, RadacctRow>(&query)
            .bind(status)
            .bind(i64::from(page.page_size()))
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(map_sqlx)?;
        let items = rows
            .into_iter()
            .map(AccountingSession::try_from)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Page::new(items, page, total.max(0) as u64))
    }
}
