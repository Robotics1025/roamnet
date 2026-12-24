//! ProvisionNetworkAccess use case — saga/process manager.
//! Coordinates RADIUS ACL creation, Go agent provisioning, and VPN provisioning.
//! Executes compensating actions automatically when a later step fails.

use std::sync::Arc;

use crate::application::ports::{
    AgentClient, AgentProvisioningCommand, AgentRevokeCommand, EventPublisher, RadiusProvisioner,
    VpnProvisioner,
};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::UserId;

/// Command for provisioning network access.
#[derive(Debug, Clone)]
pub struct ProvisionNetworkAccessCommand {
    pub router_id: String,
    pub user_id: String,
    pub subscription_id: String,
    pub hotspot_username: String,
    pub hotspot_password: String,
    pub hotspot_profile: String,
    pub queue_target: String,
    pub queue_max_limit: String,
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
        let user_id = UserId::new(cmd.user_id.clone());

        // Step 1: Provision RADIUS ACL
        if let Err(err) = self.radius.provision(&user_id, &cmd.subscription_id).await {
            self.events.publish(DomainEvent::AccessProvisionFailed {
                subscription_id: cmd.subscription_id,
                reason: err.to_string(),
            });
            return Err(err);
        }

        // Step 2: Apply via Go agent (hotspot user + speed queue)
        let agent_command = AgentProvisioningCommand {
            router_id: cmd.router_id.clone(),
            user_id: cmd.user_id.clone(),
            subscription_id: cmd.subscription_id.clone(),
            hotspot_username: cmd.hotspot_username.clone(),
            hotspot_password: cmd.hotspot_password.clone(),
            hotspot_profile: cmd.hotspot_profile.clone(),
            queue_target: cmd.queue_target.clone(),
            queue_max_limit: cmd.queue_max_limit.clone(),
            vpn_source: "rust_wireguard".into(),
        };
        if let Err(err) = self.agent.apply_provisioning(&agent_command).await {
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
                let _ = self
                    .agent
                    .revoke_provisioning(&AgentRevokeCommand {
                        router_id: cmd.router_id.clone(),
                        subscription_id: cmd.subscription_id.clone(),
                        hotspot_username: cmd.hotspot_username.clone(),
                        queue_target: cmd.queue_target.clone(),
                        vpn_source: "rust_wireguard".into(),
                    })
                    .await;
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

    /// Dispatch the router-side portion for a dashboard-managed HotSpot command.
    pub async fn apply_to_router(
        &self,
        command: AgentProvisioningCommand,
    ) -> Result<(), DomainError> {
        if command.router_id.trim().is_empty()
            || command.user_id.trim().is_empty()
            || command.subscription_id.trim().is_empty()
            || command.hotspot_username.trim().is_empty()
            || command.hotspot_password.is_empty()
            || command.hotspot_profile.trim().is_empty()
            || command.queue_target.trim().is_empty()
            || command.queue_max_limit.trim().is_empty()
        {
            return Err(DomainError::Persistence(
                "complete router provisioning details are required".into(),
            ));
        }
        self.agent.apply_provisioning(&command).await
    }

    /// Explicit compensating action: revoke VPN, agent state, and RADIUS ACL (best effort).
    pub async fn compensate(
        &self,
        command: &AgentRevokeCommand,
        peer_id: Option<&str>,
    ) -> Result<(), DomainError> {
        if let Some(peer) = peer_id {
            let _ = self.vpn.deprovision(peer).await;
        }
        let _ = self.agent.revoke_provisioning(command).await;
        let _ = self.radius.deprovision(&command.subscription_id).await;
        Ok(())
    }
}
