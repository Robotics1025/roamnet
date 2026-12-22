//! ProvisionNetworkAccess use case — saga/process manager.
//! Coordinates RADIUS ACL creation, Go agent provisioning, and VPN provisioning.
//! Executes compensating actions automatically when a later step fails.

use std::sync::Arc;

use crate::application::ports::{
    AgentClient, EventPublisher, RadiusProvisioner, VpnProvisioner,
};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::UserId;

/// Command for provisioning network access.
#[derive(Debug, Clone)]
pub struct ProvisionNetworkAccessCommand {
    pub user_id: String,
    pub subscription_id: String,
}

/// Result returned when provisioning succeeds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProvisioningResult {
    pub subscription_id: String,
    pub peer_key: String,
}

/// Saga / process manager that coordinates provisioning across multiple domains.
///
/// Flow:
///   1. Create RADIUS ACL entries (radcheck/radusergroup)
///   2. Apply hotspot user + queue via Go agent (idempotent command)
///   3. Provision WireGuard VPN peer
///   4. On failure in step 2 or 3: compensate completed steps and emit AccessProvisionFailed
pub struct ProvisionNetworkAccess {
    radius: Arc<dyn RadiusProvisioner>,
    agent: Arc<dyn AgentClient>,
    vpn: Arc<dyn VpnProvisioner>,
    events: Arc<dyn EventPublisher>,
}

impl ProvisionNetworkAccess {
    pub fn new(
        radius: Arc<dyn RadiusProvisioner>,
        agent: Arc<dyn AgentClient>,
        vpn: Arc<dyn VpnProvisioner>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            radius,
            agent,
            vpn,
            events,
        }
    }

    pub async fn execute(
        &self,
        cmd: ProvisionNetworkAccessCommand,
    ) -> Result<ProvisioningResult, DomainError> {
        let user_id = UserId::new(cmd.user_id);

        // Step 1: Provision RADIUS ACL
        if let Err(err) = self.radius.provision(&user_id, &cmd.subscription_id).await {
            self.events.publish(DomainEvent::AccessProvisionFailed {
                subscription_id: cmd.subscription_id,
                reason: err.to_string(),
            });
            return Err(err);
        }

        // Step 2: Apply via Go agent (hotspot user + speed queue)
        if let Err(err) = self.agent.apply_provisioning(&user_id, &cmd.subscription_id).await {
            let _ = self.radius.deprovision(&cmd.subscription_id).await;
            self.events.publish(DomainEvent::AccessProvisionFailed {
                subscription_id: cmd.subscription_id,
                reason: err.to_string(),
            });
            return Err(err);
        }

        // Step 3: Provision VPN (WireGuard peer)
        let peer_key = match self.vpn.provision(&user_id).await {
            Ok(key) => key,
            Err(err) => {
                let _ = self.agent.revoke_provisioning(&cmd.subscription_id).await;
                let _ = self.radius.deprovision(&cmd.subscription_id).await;
                self.events.publish(DomainEvent::AccessProvisionFailed {
                    subscription_id: cmd.subscription_id,
                    reason: err.to_string(),
                });
                return Err(err);
            }
        };

        self.events.publish(DomainEvent::AccessProvisioned {
            subscription_id: cmd.subscription_id.clone(),
            peer_key: peer_key.clone(),
        });

        Ok(ProvisioningResult {
            subscription_id: cmd.subscription_id,
            peer_key,
        })
    }

    /// Explicit compensating action: revoke VPN, agent state, and RADIUS ACL (best effort).
    pub async fn compensate(&self, subscription_id: &str, peer_id: Option<&str>) -> Result<(), DomainError> {
        if let Some(peer) = peer_id {
            let _ = self.vpn.deprovision(peer).await;
        }
        let _ = self.agent.revoke_provisioning(subscription_id).await;
        let _ = self.radius.deprovision(subscription_id).await;
        Ok(())
    }
}
