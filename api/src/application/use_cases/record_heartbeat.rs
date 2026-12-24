//! Edge router heartbeat, telemetry, and inventory use cases.

use std::sync::Arc;

use crate::application::ports::{
    Clock, EventPublisher, RouterHeartbeatRepository, RouterRepository,
};
use crate::domain::edge::{
    RouterHealth, RouterHeartbeat, RouterId, RouterRecord, RouterTelemetry, RouterView,
};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;

#[derive(Debug, Clone)]
pub struct RecordHeartbeatCommand {
    pub router_id: String,
    pub status: String,
    pub wan_up: bool,
    pub tunnel_up: bool,
    pub cpu_percent: u8,
    pub active_peers: u32,
}

pub struct RecordHeartbeat {
    heartbeats: Arc<dyn RouterHeartbeatRepository>,
    inventory: Arc<dyn RouterRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
}

impl RecordHeartbeat {
    pub fn new(
        heartbeats: Arc<dyn RouterHeartbeatRepository>,
        inventory: Arc<dyn RouterRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            heartbeats,
            inventory,
            clock,
            events,
        }
    }

    pub async fn execute(
        &self,
        cmd: RecordHeartbeatCommand,
    ) -> Result<RouterHeartbeat, DomainError> {
        let router_id = RouterId::new(&cmd.router_id)?;
        let health = RouterHealth::parse(&cmd.status)?;
        let seen_at = self.clock.now();

        let telemetry = RouterTelemetry::new(
            router_id.clone(),
            health,
            cmd.wan_up,
            cmd.tunnel_up,
            cmd.cpu_percent,
            cmd.active_peers,
            seen_at,
        )?;
        self.inventory.record_telemetry(&telemetry).await?;

        let effective_status = if !cmd.wan_up || !cmd.tunnel_up {
            RouterHealth::Failed
        } else {
            health
        };
        let heartbeat = RouterHeartbeat::new(router_id, effective_status, seen_at);
        self.heartbeats.upsert(&heartbeat).await?;

        self.events.publish(DomainEvent::RouterHeartbeatReceived {
            router_id: heartbeat.router_id().as_str().to_string(),
            status: heartbeat.status().as_str().to_string(),
            seen_at,
        });
        Ok(heartbeat)
    }
}

pub struct ListRouters {
    heartbeats: Arc<dyn RouterHeartbeatRepository>,
    inventory: Arc<dyn RouterRepository>,
}

impl ListRouters {
    pub fn new(
        heartbeats: Arc<dyn RouterHeartbeatRepository>,
        inventory: Arc<dyn RouterRepository>,
    ) -> Self {
        Self {
            heartbeats,
            inventory,
        }
    }

    pub async fn execute(&self) -> Result<Vec<RouterView>, DomainError> {
        let mut records = self.inventory.all().await?;
        let heartbeats = self.heartbeats.all().await?;

        let mut views: Vec<RouterView> = Vec::new();
        for hb in &heartbeats {
            let rec = records
                .iter()
                .position(|r| r.router_id() == hb.router_id())
                .map(|i| records.remove(i));
            views.push(merge_view(rec.as_ref(), Some(hb)));
        }
        for rec in records {
            views.push(merge_view(Some(&rec), None));
        }

        views.sort_by(|a, b| {
            status_rank(&a.status)
                .cmp(&status_rank(&b.status))
                .then_with(|| {
                    let an = a
                        .name
                        .clone()
                        .unwrap_or_else(|| a.router_id.clone())
                        .to_lowercase();
                    let bn = b
                        .name
                        .clone()
                        .unwrap_or_else(|| b.router_id.clone())
                        .to_lowercase();
                    an.cmp(&bn)
                })
        });
        Ok(views)
    }
}

fn status_rank(status: &str) -> u8 {
    match status {
        "online" => 0,
        "degraded" | "warning" => 1,
        "pending_onboarding" => 2,
        _ => 3,
    }
}

fn merge_view(record: Option<&RouterRecord>, heartbeat: Option<&RouterHeartbeat>) -> RouterView {
    let router_id = record
        .map(|r| r.router_id().as_str().to_string())
        .or_else(|| heartbeat.map(|h| h.router_id().as_str().to_string()))
        .unwrap_or_default();
    let status = record
        .filter(|r| r.last_seen_at() > 0)
        .map(|r| r.health().as_str().to_string())
        .or_else(|| heartbeat.map(|h| h.status().as_str().to_string()))
        .or_else(|| record.map(|r| r.health().as_str().to_string()))
        .unwrap_or_else(|| "pending_onboarding".to_string());
    let seen_at = record
        .map(|r| r.last_seen_at())
        .filter(|&t| t > 0)
        .or_else(|| heartbeat.map(|h| h.seen_at()))
        .unwrap_or(0);

    RouterView {
        router_id,
        name: record.map(|r| r.name().to_string()),
        site: record.map(|r| r.site().to_string()),
        model: record.map(|r| r.model().to_string()),
        management_address: record.map(|r| r.management_address().to_string()),
        platform: record.map(|r| r.platform().to_string()),
        latitude: record.and_then(|r| r.latitude()),
        longitude: record.and_then(|r| r.longitude()),
        notes: record
            .map(|r| r.notes().to_string())
            .filter(|s| !s.is_empty()),
        registered_at: record.map(|r| r.created_at()),
        status,
        seen_at,
        max_peers: record.map(|r| r.max_peers()).unwrap_or(50),
        active_peers: record.map(|r| r.active_peers()).unwrap_or(0),
        bandwidth_mbps: record.map(|r| r.bandwidth_mbps()).unwrap_or(100),
        wan_up: record.map(|r| r.wan_up()).unwrap_or(false),
        tunnel_up: record.map(|r| r.tunnel_up()).unwrap_or(false),
        cpu_percent: record.map(|r| r.cpu_percent()).unwrap_or(0),
    }
}

#[derive(Debug, Clone)]
pub struct RegisterRouterCommand {
    pub name: String,
    pub site: String,
    pub model: String,
    pub management_address: String,
    pub platform: String,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: String,
    pub max_peers: u32,
    pub bandwidth_mbps: u32,
}

pub struct RegisterRouter {
    inventory: Arc<dyn RouterRepository>,
    heartbeats: Arc<dyn RouterHeartbeatRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
}

impl RegisterRouter {
    pub fn new(
        inventory: Arc<dyn RouterRepository>,
        heartbeats: Arc<dyn RouterHeartbeatRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            inventory,
            heartbeats,
            clock,
            events,
        }
    }

    pub async fn execute(&self, cmd: RegisterRouterCommand) -> Result<RouterView, DomainError> {
        let now = self.clock.now();
        let slug: String = cmd
            .name
            .trim()
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
            .collect::<String>()
            .split('-')
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("-");
        let suffix = &format!("{:x}", now ^ ((cmd.site.len() as u64) << 8));
        let base = if slug.is_empty() {
            "router".to_string()
        } else {
            slug.chars().take(32).collect()
        };
        let router_id = RouterId::new(format!("rtr-{}-{}", base, suffix))?;

        let record = RouterRecord::new(
            router_id.clone(),
            cmd.name,
            cmd.site,
            cmd.model,
            cmd.management_address,
            cmd.platform,
            cmd.latitude,
            cmd.longitude,
            cmd.notes,
            now,
            cmd.max_peers,
            cmd.bandwidth_mbps,
        )?;
        self.inventory.insert(&record).await?;
        self.events.publish(DomainEvent::RouterRegistered {
            router_id: record.router_id().as_str().to_string(),
            name: record.name().to_string(),
            site: record.site().to_string(),
        });

        let heartbeat = self.heartbeats.find_by_id(&router_id).await?;
        Ok(merge_view(Some(&record), heartbeat.as_ref()))
    }
}
