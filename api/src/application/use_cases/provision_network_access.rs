//! ProvisionNetworkAccess use case — saga/process manager.
//! Coordinates RADIUS ACL creation, Go agent provisioning, and VPN provisioning.
//! Emits compensating actions on failure.

use std::sync::Arc;

use crate::application::ports::{
    RadiusProvisioner, VpnProvisioner, VoucherRepository,
};
use crate::domain::error::DomainError;
use crate::domain::user::UserId;

/// Command for provisioning network access.
#[derive(Debug, Clone)]
pub struct ProvisionNetworkAccessCommand {
    pub subscription_id: String,
}

/// Saga / process manager that coordinates provisioning across multiple domains.
///
/// Flow:
///   1. Create RADIUS ACL entries (radcheck/radusergroup)
///   2. Apply hotspot user + queue via Go agent (idempotent command)
///   3. Provision WireGuard VPN peer
///   4. On failure: compensate RADIUS + deprovision VPN
///
/// Dependencies: only ports — no SQLx, no Axum, no RouterOS directly.
pub struct ProvisionNetworkAccess {
    radius: Arc<dyn RadiusProvisioner>,
    vpn: Arc<dyn VpnProvisioner>,
    vouchers: Arc<dyn VoucherRepository>,
}

impl ProvisionNetworkAccess {
    pub fn new(
        radius: Arc<dyn RadiusProvisioner>,
        vpn: Arc<dyn VpnProvisioner>,
        vouchers: Arc<dyn VoucherRepository>,
    ) -> Self {
        Self { radius, vpn, vouchers }
    }

    pub async fn execute(&self, subscription_id: String) -> Result<(), DomainError> {
        // Step 1: Provision RADIUS ACL
        self.radius.provision(&UserId::new(subscription_id.clone()), &subscription_id)
            .await
            .map_err(DomainError::from)?;

        // Step 2: Apply via Go agent (hotspot user + speed queue)
        // TODO: In Phase 4, this sends an idempotent command to the Go agent.
        // For now, we just coordinate the steps.

        // Step 3: Provision VPN (WireGuard peer)
        let _peer_key = self.vpn.provision(&UserId::new(subscription_id.clone()))
            .await
            .map_err(DomainError::from)?;

        // Step 4: If any step fails above, compensation will be called.
        // For now, we just coordinate the forward direction.

        Ok(())
    }

    /// Compensating action: deprovision RADIUS and VPN on failure.
    pub async fn compensate(&self, subscription_id: String) -> Result<(), DomainError> {
        // Deprovision VPN peer (best-effort, ignore errors)
        let _ = self.vpn.deprovision(&format!("wg-peer-{}", subscription_id))
            .await;

        // Deprovision RADIUS ACL (best-effort, ignore errors)
        let _ = self.radius.deprovision(&subscription_id)
            .await;

        Ok(())
    }
}
