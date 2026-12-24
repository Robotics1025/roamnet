//! ProvisionVpn use case — one business action.
//! Provision a WireGuard VPN peer for a user.
//! Depends only on domain types and ports, never on SQLx or Axum.

use std::sync::Arc;

use crate::application::ports::VpnProvisioner;
use crate::domain::error::DomainError;
use crate::domain::user::UserId;

/// Command for VPN provisioning.
#[derive(Debug, Clone)]
pub struct ProvisionVpnCommand {
    pub user_id: String,
}

/// One business action = one application service.
/// It depends only on domain types and ports, never on SQLx or Axum.
pub struct ProvisionVpn {
    vpn: Arc<dyn VpnProvisioner>,
}

impl ProvisionVpn {
    pub fn new(vpn: Arc<dyn VpnProvisioner>) -> Self {
        Self { vpn }
    }

    pub async fn execute(&self, user_id: String) -> Result<String, DomainError> {
        let peer_key = self
            .vpn
            .provision(&UserId::new(user_id.clone()))
            .await
            .map_err(DomainError::from)?;
        Ok(peer_key)
    }
}
