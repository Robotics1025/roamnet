//! Fail-closed adapters used when RADIUS, the edge agent, or WireGuard are not configured.

use async_trait::async_trait;

use crate::application::ports::{
    AgentClient, AgentProvisioningCommand, AgentRevokeCommand, IssuedOtp, OtpService,
    PaymentVerifier, RadiusProvisioner, VpnProvisioner,
};
use crate::domain::error::DomainError;
use crate::domain::user::UserId;

fn missing(component: &str) -> DomainError {
    DomainError::NotConfigured(format!("{component} is not configured"))
}

pub struct UnconfiguredRadius;

#[async_trait]
impl RadiusProvisioner for UnconfiguredRadius {
    async fn provision(
        &self,
        _user_id: &UserId,
        _subscription_id: &str,
    ) -> Result<(), DomainError> {
        Err(missing("FreeRADIUS provisioning"))
    }

    async fn deprovision(&self, _subscription_id: &str) -> Result<(), DomainError> {
        Err(missing("FreeRADIUS provisioning"))
    }
}

pub struct UnconfiguredAgent;

#[async_trait]
impl AgentClient for UnconfiguredAgent {
    async fn apply_provisioning(
        &self,
        _command: &AgentProvisioningCommand,
    ) -> Result<(), DomainError> {
        Err(missing("edge agent"))
    }

    async fn revoke_provisioning(&self, _command: &AgentRevokeCommand) -> Result<(), DomainError> {
        Err(missing("edge agent"))
    }
}

pub struct UnconfiguredVpn;

#[async_trait]
impl VpnProvisioner for UnconfiguredVpn {
    async fn provision(&self, _user_id: &UserId) -> Result<String, DomainError> {
        Err(missing("WireGuard"))
    }

    async fn deprovision(&self, _peer_id: &str) -> Result<(), DomainError> {
        Err(missing("WireGuard"))
    }
}

pub struct UnconfiguredOtp;

#[async_trait]
impl OtpService for UnconfiguredOtp {
    async fn request(&self, _phone: &str) -> Result<IssuedOtp, DomainError> {
        Err(missing("SMS OTP delivery"))
    }

    async fn verify(&self, _phone: &str, _code: &str, _otp_token: &str) -> Result<(), DomainError> {
        Err(missing("SMS OTP delivery"))
    }
}

pub struct UnconfiguredPaymentVerifier;

#[async_trait]
impl PaymentVerifier for UnconfiguredPaymentVerifier {
    async fn verify(
        &self,
        _token: &str,
        _amount_cents: u64,
        _currency: &str,
    ) -> Result<String, DomainError> {
        Err(missing("Mobile Money payment verification"))
    }
}
