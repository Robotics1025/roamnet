//! ConnectVpn — verifies an active subscription with remaining quota, selects the
//! least-loaded healthy exit router, and provisions a WireGuard tunnel for the customer.

use std::sync::Arc;

use crate::application::ports::{
    Clock, EventPublisher, RouterRepository, SubscriptionRepository, VpnProvisioner,
};
use crate::domain::edge::RouterRecord;
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::UserId;

const MAX_HEARTBEAT_STALE_SECS: u64 = 180;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConnectVpnResult {
    pub subscription_id: String,
    pub exit_router_id: String,
    pub exit_router_name: String,
    pub exit_router_site: String,
    pub remaining_bytes: u64,
    pub expires_at: u64,
    pub wireguard_config: String,
}

pub struct ConnectVpn {
    subscriptions: Arc<dyn SubscriptionRepository>,
    routers: Arc<dyn RouterRepository>,
    vpn: Arc<dyn VpnProvisioner>,
    clock: Arc<dyn Clock>,
    events: Arc<dyn EventPublisher>,
}

impl ConnectVpn {
    pub fn new(
        subscriptions: Arc<dyn SubscriptionRepository>,
        routers: Arc<dyn RouterRepository>,
        vpn: Arc<dyn VpnProvisioner>,
        clock: Arc<dyn Clock>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            subscriptions,
            routers,
            vpn,
            clock,
            events,
        }
    }

    pub async fn execute(&self, user_id: &str) -> Result<ConnectVpnResult, DomainError> {
        let now = self.clock.now();
        let sub = self
            .subscriptions
            .find_active_by_user(user_id)
            .await?
            .ok_or_else(|| DomainError::SubscriptionNotFound(user_id.to_string()))?;

        sub.ensure_usable(now)?;

        let routers = self.routers.all().await?;
        let exit =
            select_best_exit_router(&routers, now).ok_or(DomainError::NoHealthyExitRouter)?;

        let uid = UserId::new(user_id);
        let wireguard_config = self.vpn.provision(&uid).await?;

        self.events.publish(DomainEvent::VpnTunnelConnected {
            session_id: format!("wg-{}", sub.id().as_str()),
            user_id: user_id.to_string(),
            subscription_id: sub.id().as_str().to_string(),
            router_id: exit.router_id().as_str().to_string(),
        });

        Ok(ConnectVpnResult {
            subscription_id: sub.id().as_str().to_string(),
            exit_router_id: exit.router_id().as_str().to_string(),
            exit_router_name: exit.name().to_string(),
            exit_router_site: exit.site().to_string(),
            remaining_bytes: sub.remaining_bytes(),
            expires_at: sub.expires_at(),
            wireguard_config,
        })
    }
}

fn select_best_exit_router<'a>(routers: &'a [RouterRecord], now: u64) -> Option<&'a RouterRecord> {
    routers
        .iter()
        .filter(|r| r.is_eligible_for_egress(now, MAX_HEARTBEAT_STALE_SECS))
        .min_by(|a, b| {
            a.load_ratio()
                .partial_cmp(&b.load_ratio())
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.cpu_percent().cmp(&b.cpu_percent()))
        })
}
