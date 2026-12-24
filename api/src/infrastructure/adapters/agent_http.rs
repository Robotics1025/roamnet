//! HTTP adapter for dispatching provisioning commands to a site's Go agent.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::application::ports::{AgentClient, AgentProvisioningCommand, AgentRevokeCommand};
use crate::domain::error::DomainError;

const PROVISION_PATH: &str = "/commands/provision";
const REVOKE_PATH: &str = "/commands/revoke";

#[derive(Serialize)]
struct ProvisionRequest<'a> {
    router_id: &'a str,
    user_id: &'a str,
    subscription_id: &'a str,
    hotspot_username: &'a str,
    hotspot_password: &'a str,
    hotspot_profile: &'a str,
    queue_target: &'a str,
    queue_max_limit: &'a str,
    vpn_source: &'a str,
}

#[derive(Serialize)]
struct RevokeRequest<'a> {
    router_id: &'a str,
    subscription_id: &'a str,
    hotspot_username: &'a str,
    queue_target: &'a str,
    vpn_source: &'a str,
}

#[derive(Clone)]
pub struct HttpAgentClient {
    base_url: String,
    api_key: String,
    client: Client,
}

impl HttpAgentClient {
    pub fn new(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self, DomainError> {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let api_key = api_key.into();
        if base_url.is_empty() || api_key.trim().is_empty() || timeout.is_zero() {
            return Err(DomainError::Persistence(
                "agent URL, API key, and a positive timeout are required".into(),
            ));
        }
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| DomainError::Persistence(format!("build agent HTTP client: {e}")))?;
        Ok(Self {
            base_url,
            api_key,
            client,
        })
    }

    async fn dispatch<T: Serialize>(
        &self,
        path: &str,
        operation: &str,
        identity: &str,
        body: &T,
    ) -> Result<(), DomainError> {
        let key = idempotency_key(operation, identity);
        let response = self
            .client
            .post(format!("{}{path}", self.base_url))
            .header("X-API-Key", &self.api_key)
            .header("Idempotency-Key", key)
            .json(body)
            .send()
            .await
            .map_err(|e| DomainError::Persistence(format!("agent command request failed: {e}")))?;

        if response.status().is_success() {
            return Ok(());
        }
        let status = response.status();
        let detail = response.text().await.unwrap_or_default();
        Err(DomainError::Persistence(format!(
            "agent command returned {}{}",
            status,
            if detail.is_empty() {
                String::new()
            } else {
                format!(": {}", detail.chars().take(256).collect::<String>())
            }
        )))
    }
}

fn idempotency_key(operation: &str, identity: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"roamnet-agent-command-v1\0");
    hasher.update(operation.as_bytes());
    hasher.update(b"\0");
    hasher.update(identity.as_bytes());
    format!("roamnet-{}", hex_digest(hasher.finalize().as_slice()))
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

#[async_trait]
impl AgentClient for HttpAgentClient {
    async fn apply_provisioning(
        &self,
        command: &AgentProvisioningCommand,
    ) -> Result<(), DomainError> {
        let identity = format!("{}:{}", command.user_id, command.subscription_id);
        let body = ProvisionRequest {
            router_id: &command.router_id,
            user_id: &command.user_id,
            subscription_id: &command.subscription_id,
            hotspot_username: &command.hotspot_username,
            hotspot_password: &command.hotspot_password,
            hotspot_profile: &command.hotspot_profile,
            queue_target: &command.queue_target,
            queue_max_limit: &command.queue_max_limit,
            vpn_source: &command.vpn_source,
        };
        self.dispatch(PROVISION_PATH, "provision", &identity, &body)
            .await
    }

    async fn revoke_provisioning(&self, command: &AgentRevokeCommand) -> Result<(), DomainError> {
        let body = RevokeRequest {
            router_id: &command.router_id,
            subscription_id: &command.subscription_id,
            hotspot_username: &command.hotspot_username,
            queue_target: &command.queue_target,
            vpn_source: &command.vpn_source,
        };
        self.dispatch(REVOKE_PATH, "revoke", &command.subscription_id, &body)
            .await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{
        Json, Router,
        extract::State,
        http::{HeaderMap, StatusCode},
        routing::post,
    };
    use serde_json::{Value, json};
    use std::{
        net::SocketAddr,
        sync::{Arc, Mutex},
    };
    use tokio::net::TcpListener;

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<(String, String, Value)>>>);

    async fn capture_request(
        State(capture): State<Capture>,
        headers: HeaderMap,
        Json(body): Json<Value>,
    ) -> StatusCode {
        capture.0.lock().unwrap().push((
            headers
                .get("x-api-key")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .into(),
            headers
                .get("idempotency-key")
                .and_then(|v| v.to_str().ok())
                .unwrap_or_default()
                .into(),
            body,
        ));
        StatusCode::NO_CONTENT
    }

    async fn test_server() -> (String, Capture, tokio::task::JoinHandle<()>) {
        let capture = Capture::default();
        let app = Router::new()
            .route(PROVISION_PATH, post(capture_request))
            .route(REVOKE_PATH, post(capture_request))
            .with_state(capture.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr: SocketAddr = listener.local_addr().unwrap();
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (format!("http://{addr}"), capture, task)
    }

    #[tokio::test]
    async fn sends_authenticated_idempotent_provision_and_revoke_commands() {
        let (url, capture, server) = test_server().await;
        let client = HttpAgentClient::new(url, "secret", Duration::from_secs(2)).unwrap();
        let provision = AgentProvisioningCommand {
            router_id: "rtr-1".into(),
            user_id: "usr-1".into(),
            subscription_id: "sub-1".into(),
            hotspot_username: "usr-1".into(),
            hotspot_password: "test-password".into(),
            hotspot_profile: "default".into(),
            queue_target: "10.20.0.10/32".into(),
            queue_max_limit: "10M/10M".into(),
            vpn_source: "rust_wireguard".into(),
        };
        let revoke = AgentRevokeCommand {
            router_id: "rtr-1".into(),
            subscription_id: "sub-1".into(),
            hotspot_username: "usr-1".into(),
            queue_target: "10.20.0.10/32".into(),
            vpn_source: "rust_wireguard".into(),
        };
        client.apply_provisioning(&provision).await.unwrap();
        client.revoke_provisioning(&revoke).await.unwrap();
        server.abort();

        let requests = capture.0.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].0, "secret");
        assert!(requests[0].1.starts_with("roamnet-"));
        assert_eq!(
            requests[0].2,
            json!({"router_id":"rtr-1","user_id":"usr-1","subscription_id":"sub-1","hotspot_username":"usr-1","hotspot_password":"test-password","hotspot_profile":"default","queue_target":"10.20.0.10/32","queue_max_limit":"10M/10M","vpn_source":"rust_wireguard"})
        );
        assert_eq!(requests[1].0, "secret");
        assert_ne!(requests[0].1, requests[1].1);
        assert_eq!(
            requests[1].2,
            json!({"router_id":"rtr-1","subscription_id":"sub-1","hotspot_username":"usr-1","queue_target":"10.20.0.10/32","vpn_source":"rust_wireguard"})
        );
        assert_eq!(requests[0].1, idempotency_key("provision", "usr-1:sub-1"));
    }

    #[test]
    fn rejects_missing_configuration_and_non_positive_timeout() {
        assert!(HttpAgentClient::new("", "secret", Duration::from_secs(1)).is_err());
        assert!(HttpAgentClient::new("http://localhost", " ", Duration::from_secs(1)).is_err());
        assert!(HttpAgentClient::new("http://localhost", "secret", Duration::ZERO).is_err());
    }
}
