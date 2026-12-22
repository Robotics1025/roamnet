//! Edge Management bounded context. Tracks router identity and heartbeats.

use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct RouterId(String);

impl RouterId {
    pub fn new(raw: impl AsRef<str>) -> Result<Self, DomainError> {
        let value = raw.as_ref().trim();
        if value.is_empty() || value.len() > 120 {
            return Err(DomainError::InvalidRouterHeartbeat(
                "router_id must be between 1 and 120 characters".to_string(),
            ));
        }
        Ok(Self(value.to_string()))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouterStatus {
    Online,
    Warning,
    Offline,
}

impl RouterStatus {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        match raw.trim().to_lowercase().as_str() {
            "online" => Ok(Self::Online),
            "warning" => Ok(Self::Warning),
            "offline" => Ok(Self::Offline),
            other => Err(DomainError::InvalidRouterHeartbeat(format!(
                "unknown router status: {other}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            RouterStatus::Online => "online",
            RouterStatus::Warning => "warning",
            RouterStatus::Offline => "offline",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterHeartbeat {
    router_id: RouterId,
    status: RouterStatus,
    seen_at: u64,
}

impl RouterHeartbeat {
    pub fn new(router_id: RouterId, status: RouterStatus, seen_at: u64) -> Self {
        Self {
            router_id,
            status,
            seen_at,
        }
    }

    pub fn router_id(&self) -> &RouterId {
        &self.router_id
    }

    pub fn status(&self) -> RouterStatus {
        self.status
    }

    pub fn seen_at(&self) -> u64 {
        self.seen_at
    }
}
