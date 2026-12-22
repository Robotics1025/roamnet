//! Edge router heartbeat use cases.

use std::sync::Arc;

use crate::application::ports::{Clock, EventPublisher, RouterHeartbeatRepository};
use crate::domain::edge::{RouterHeartbeat, RouterId, RouterStatus};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;

#[derive(Debug, Clone)]
pub struct RecordHeartbeatCommand {
    pub router_id: String,
    pub status: String,
}

pub struct RecordHeartbeat {
    routers: Arc<dyn RouterHeartbeatRepository>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
}

impl RecordHeartbeat {
    pub fn new(
        routers: Arc<dyn RouterHeartbeatRepository>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            routers,
            clock,
            events,
        }
    }

    pub async fn execute(&self, cmd: RecordHeartbeatCommand) -> Result<RouterHeartbeat, DomainError> {
        let router_id = RouterId::new(&cmd.router_id)?;
        let status = RouterStatus::parse(&cmd.status)?;
        let seen_at = self.clock.now();
        let heartbeat = RouterHeartbeat::new(router_id, status, seen_at);

        self.routers.upsert(&heartbeat).await?;

        self.events.publish(DomainEvent::RouterHeartbeatReceived {
            router_id: heartbeat.router_id().as_str().to_string(),
            status: heartbeat.status().as_str().to_string(),
            seen_at,
        });

        Ok(heartbeat)
    }
}

pub struct ListRouters {
    routers: Arc<dyn RouterHeartbeatRepository>,
}

impl ListRouters {
    pub fn new(routers: Arc<dyn RouterHeartbeatRepository>) -> Self {
        Self { routers }
    }

    pub async fn execute(&self) -> Result<Vec<RouterHeartbeat>, DomainError> {
        self.routers.all().await
    }
}
