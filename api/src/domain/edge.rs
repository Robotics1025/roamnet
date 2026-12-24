//! Edge Management bounded context. Tracks distributed MikroTik exit nodes,
//! onboarding state, live health telemetry, and egress eligibility.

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
pub enum RouterHealth {
    PendingOnboarding,
    Online,
    Degraded,
    Offline,
    Failed,
}

impl RouterHealth {
    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "pending" | "pending_onboarding" | "waiting" => Ok(Self::PendingOnboarding),
            "online" => Ok(Self::Online),
            "degraded" | "warning" => Ok(Self::Degraded),
            "offline" => Ok(Self::Offline),
            "failed" | "error" => Ok(Self::Failed),
            other => Err(DomainError::InvalidRouterHeartbeat(format!(
                "unknown router health status: {other}"
            ))),
        }
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::PendingOnboarding => "pending_onboarding",
            Self::Online => "online",
            Self::Degraded => "degraded",
            Self::Offline => "offline",
            Self::Failed => "failed",
        }
    }
}

// Keep RouterStatus alias for compatibility with existing callers where needed.
pub type RouterStatus = RouterHealth;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterTelemetry {
    router_id: RouterId,
    health: RouterHealth,
    wan_up: bool,
    tunnel_up: bool,
    cpu_percent: u8,
    active_peers: u32,
    seen_at: u64,
}

impl RouterTelemetry {
    pub fn new(
        router_id: RouterId,
        health: RouterHealth,
        wan_up: bool,
        tunnel_up: bool,
        cpu_percent: u8,
        active_peers: u32,
        seen_at: u64,
    ) -> Result<Self, DomainError> {
        if cpu_percent > 100 {
            return Err(DomainError::InvalidRouterHeartbeat(
                "cpu_percent must be <= 100".to_string(),
            ));
        }
        Ok(Self {
            router_id,
            health,
            wan_up,
            tunnel_up,
            cpu_percent,
            active_peers,
            seen_at,
        })
    }

    pub fn router_id(&self) -> &RouterId {
        &self.router_id
    }
    pub fn health(&self) -> RouterHealth {
        self.health
    }
    pub fn wan_up(&self) -> bool {
        self.wan_up
    }
    pub fn tunnel_up(&self) -> bool {
        self.tunnel_up
    }
    pub fn cpu_percent(&self) -> u8 {
        self.cpu_percent
    }
    pub fn active_peers(&self) -> u32 {
        self.active_peers
    }
    pub fn seen_at(&self) -> u64 {
        self.seen_at
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterHeartbeat {
    router_id: RouterId,
    status: RouterHealth,
    seen_at: u64,
}

impl RouterHeartbeat {
    pub fn new(router_id: RouterId, status: RouterHealth, seen_at: u64) -> Self {
        Self {
            router_id,
            status,
            seen_at,
        }
    }

    pub fn router_id(&self) -> &RouterId {
        &self.router_id
    }

    pub fn status(&self) -> RouterHealth {
        self.status
    }

    pub fn seen_at(&self) -> u64 {
        self.seen_at
    }
}

/// Admin-registered provider router in the distributed exit-node pool.
#[derive(Debug, Clone, PartialEq)]
pub struct RouterRecord {
    router_id: RouterId,
    name: String,
    site: String,
    model: String,
    management_address: String,
    platform: String,
    latitude: Option<f64>,
    longitude: Option<f64>,
    notes: String,
    created_at: u64,
    max_peers: u32,
    bandwidth_mbps: u32,
    active_peers: u32,
    wan_up: bool,
    tunnel_up: bool,
    cpu_percent: u8,
    health: RouterHealth,
    last_seen_at: u64,
}

impl RouterRecord {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        router_id: RouterId,
        name: String,
        site: String,
        model: String,
        management_address: String,
        platform: String,
        latitude: Option<f64>,
        longitude: Option<f64>,
        notes: String,
        created_at: u64,
        max_peers: u32,
        bandwidth_mbps: u32,
    ) -> Result<Self, DomainError> {
        let name = name.trim().to_string();
        let site = site.trim().to_string();
        if name.is_empty() || name.len() > 120 {
            return Err(DomainError::InvalidRouterHeartbeat(
                "router name must be between 1 and 120 characters".to_string(),
            ));
        }
        if site.is_empty() || site.len() > 160 {
            return Err(DomainError::InvalidRouterHeartbeat(
                "router site/location must be between 1 and 160 characters".to_string(),
            ));
        }
        if max_peers == 0 || bandwidth_mbps == 0 {
            return Err(DomainError::InvalidRouterHeartbeat(
                "max_peers and bandwidth_mbps must be positive".to_string(),
            ));
        }
        Ok(Self {
            router_id,
            name,
            site,
            model: model.trim().to_string(),
            management_address: management_address.trim().to_string(),
            platform: platform.trim().to_string(),
            latitude,
            longitude,
            notes: notes.trim().to_string(),
            created_at,
            max_peers,
            bandwidth_mbps,
            active_peers: 0,
            wan_up: false,
            tunnel_up: false,
            cpu_percent: 0,
            health: RouterHealth::PendingOnboarding,
            last_seen_at: 0,
        })
    }

    pub fn apply_telemetry(&mut self, telemetry: &RouterTelemetry) {
        self.health = if !telemetry.wan_up || !telemetry.tunnel_up {
            RouterHealth::Failed
        } else {
            telemetry.health
        };
        self.wan_up = telemetry.wan_up;
        self.tunnel_up = telemetry.tunnel_up;
        self.cpu_percent = telemetry.cpu_percent;
        self.active_peers = telemetry.active_peers;
        self.last_seen_at = telemetry.seen_at;
    }

    pub fn is_eligible_for_egress(&self, now: u64, max_stale_secs: u64) -> bool {
        self.health == RouterHealth::Online
            && self.wan_up
            && self.tunnel_up
            && self.active_peers < self.max_peers
            && self.last_seen_at > 0
            && now.saturating_sub(self.last_seen_at) <= max_stale_secs
    }

    pub fn load_ratio(&self) -> f64 {
        self.active_peers as f64 / self.max_peers as f64
    }

    pub fn router_id(&self) -> &RouterId {
        &self.router_id
    }
    pub fn name(&self) -> &str {
        &self.name
    }
    pub fn site(&self) -> &str {
        &self.site
    }
    pub fn model(&self) -> &str {
        &self.model
    }
    pub fn management_address(&self) -> &str {
        &self.management_address
    }
    pub fn platform(&self) -> &str {
        &self.platform
    }
    pub fn latitude(&self) -> Option<f64> {
        self.latitude
    }
    pub fn longitude(&self) -> Option<f64> {
        self.longitude
    }
    pub fn notes(&self) -> &str {
        &self.notes
    }
    pub fn created_at(&self) -> u64 {
        self.created_at
    }
    pub fn max_peers(&self) -> u32 {
        self.max_peers
    }
    pub fn bandwidth_mbps(&self) -> u32 {
        self.bandwidth_mbps
    }
    pub fn active_peers(&self) -> u32 {
        self.active_peers
    }
    pub fn wan_up(&self) -> bool {
        self.wan_up
    }
    pub fn tunnel_up(&self) -> bool {
        self.tunnel_up
    }
    pub fn cpu_percent(&self) -> u8 {
        self.cpu_percent
    }
    pub fn health(&self) -> RouterHealth {
        self.health
    }
    pub fn last_seen_at(&self) -> u64 {
        self.last_seen_at
    }
}

/// Combined view returned by the API: inventory + live health/telemetry.
#[derive(Debug, Clone, PartialEq)]
pub struct RouterView {
    pub router_id: String,
    pub name: Option<String>,
    pub site: Option<String>,
    pub model: Option<String>,
    pub management_address: Option<String>,
    pub platform: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: Option<String>,
    pub registered_at: Option<u64>,
    pub status: String,
    pub seen_at: u64,
    pub max_peers: u32,
    pub active_peers: u32,
    pub bandwidth_mbps: u32,
    pub wan_up: bool,
    pub tunnel_up: bool,
    pub cpu_percent: u8,
}
