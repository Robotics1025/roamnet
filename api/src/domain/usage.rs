//! Usage & Accounting bounded context. Models sessions recorded by RADIUS accounting.

use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SessionId(String);

impl SessionId {
    pub fn new(raw: impl AsRef<str>) -> Result<Self, DomainError> {
        let value = raw.as_ref().trim();
        if value.is_empty() || value.len() > 128 {
            return Err(DomainError::InvalidSession(
                "session id must be between 1 and 128 characters".to_string(),
            ));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionStatus {
    Active,
    Stopped,
}

impl SessionStatus {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "stopped" => Ok(Self::Stopped),
            other => Err(DomainError::InvalidSessionStatus(other.to_string())),
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Stopped => "stopped",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct UsageCounters {
    input_bytes: u64,
    output_bytes: u64,
}

impl UsageCounters {
    pub fn new(input_bytes: u64, output_bytes: u64) -> Self {
        Self {
            input_bytes,
            output_bytes,
        }
    }

    pub fn input_bytes(&self) -> u64 {
        self.input_bytes
    }
    pub fn output_bytes(&self) -> u64 {
        self.output_bytes
    }
    pub fn total_bytes(&self) -> u64 {
        self.input_bytes.saturating_add(self.output_bytes)
    }
}

/// Snapshot of a FreeRADIUS `radacct` row. `stopped_at` is absent while accounting is open.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccountingSession {
    id: SessionId,
    username: String,
    nas_ip_address: Option<String>,
    framed_ip_address: Option<String>,
    started_at: u64,
    stopped_at: Option<u64>,
    counters: UsageCounters,
}

impl AccountingSession {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: SessionId,
        username: impl Into<String>,
        nas_ip_address: Option<String>,
        framed_ip_address: Option<String>,
        started_at: u64,
        stopped_at: Option<u64>,
        counters: UsageCounters,
    ) -> Result<Self, DomainError> {
        let username = username.into();
        if username.trim().is_empty() || username.len() > 255 {
            return Err(DomainError::InvalidUsage(
                "username must be between 1 and 255 characters".to_string(),
            ));
        }
        if stopped_at.is_some_and(|stopped| stopped < started_at) {
            return Err(DomainError::InvalidUsage(
                "session stop time precedes start time".to_string(),
            ));
        }
        Ok(Self {
            id,
            username,
            nas_ip_address,
            framed_ip_address,
            started_at,
            stopped_at,
            counters,
        })
    }

    pub fn id(&self) -> &SessionId {
        &self.id
    }
    pub fn username(&self) -> &str {
        &self.username
    }
    pub fn nas_ip_address(&self) -> Option<&str> {
        self.nas_ip_address.as_deref()
    }
    pub fn framed_ip_address(&self) -> Option<&str> {
        self.framed_ip_address.as_deref()
    }
    pub fn started_at(&self) -> u64 {
        self.started_at
    }
    pub fn stopped_at(&self) -> Option<u64> {
        self.stopped_at
    }
    pub fn counters(&self) -> UsageCounters {
        self.counters
    }
    pub fn status(&self) -> SessionStatus {
        if self.stopped_at.is_some() {
            SessionStatus::Stopped
        } else {
            SessionStatus::Active
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageRequest {
    page: u32,
    page_size: u32,
}

impl PageRequest {
    pub const MAX_PAGE_SIZE: u32 = 100;

    pub fn new(page: u32, page_size: u32) -> Result<Self, DomainError> {
        if page == 0 {
            return Err(DomainError::InvalidPagination(
                "page must be at least 1".to_string(),
            ));
        }
        if page_size == 0 || page_size > Self::MAX_PAGE_SIZE {
            return Err(DomainError::InvalidPagination(format!(
                "page_size must be between 1 and {}",
                Self::MAX_PAGE_SIZE
            )));
        }
        Ok(Self { page, page_size })
    }

    pub fn page(self) -> u32 {
        self.page
    }
    pub fn page_size(self) -> u32 {
        self.page_size
    }
    pub fn offset(self) -> u64 {
        u64::from(self.page - 1) * u64::from(self.page_size)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Page<T> {
    items: Vec<T>,
    page: u32,
    page_size: u32,
    total_items: u64,
}

impl<T> Page<T> {
    pub fn new(items: Vec<T>, request: PageRequest, total_items: u64) -> Self {
        Self {
            items,
            page: request.page(),
            page_size: request.page_size(),
            total_items,
        }
    }
    pub fn items(&self) -> &[T] {
        &self.items
    }
    pub fn into_items(self) -> Vec<T> {
        self.items
    }
    pub fn page(&self) -> u32 {
        self.page
    }
    pub fn page_size(&self) -> u32 {
        self.page_size
    }
    pub fn total_items(&self) -> u64 {
        self.total_items
    }
    pub fn total_pages(&self) -> u64 {
        self.total_items.div_ceil(u64::from(self.page_size))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DisconnectReceipt {
    session_id: SessionId,
    requested_at: u64,
}

impl DisconnectReceipt {
    pub fn new(session_id: SessionId, requested_at: u64) -> Self {
        Self {
            session_id,
            requested_at,
        }
    }
    pub fn session_id(&self) -> &SessionId {
        &self.session_id
    }
    pub fn requested_at(&self) -> u64 {
        self.requested_at
    }
}
