//! Ports: interfaces owned by the application layer.
//! Infrastructure implements these; use cases depend only on these.

use std::sync::Arc;

use async_trait::async_trait;

use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::billing::subscription::{Subscription, SubscriptionId};
use crate::domain::billing::voucher::{Voucher, VoucherCode};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, User, UserId};

/// Driving-side port for user persistence.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn insert(&self, user: &User) -> Result<(), DomainError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError>;
    async fn all(&self) -> Result<Vec<User>, DomainError>;
}

/// Generates identities; injected so tests are deterministic.
pub trait IdGenerator: Send + Sync {
    fn generate(&self) -> UserId;
}

/// Publishes domain facts after a use case commits.
pub trait EventPublisher: Send + Sync {
    fn publish(&self, event: DomainEvent);
}

/// Time is injected so expiry rules are deterministic in tests.
pub trait Clock: Send + Sync {
    fn now(&self) -> u64;
}

#[async_trait]
pub trait VoucherRepository: Send + Sync {
    async fn find_by_code(&self, code: &VoucherCode) -> Result<Option<Voucher>, DomainError>;
    async fn save(&self, voucher: &Voucher) -> Result<(), DomainError>;
}

#[async_trait]
pub trait PlanRepository: Send + Sync {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError>;
}

#[async_trait]
pub trait SubscriptionRepository: Send + Sync {
    async fn find_by_user_and_plan(
        &self,
        user_id: &str,
        plan_id: &PlanId,
    ) -> Result<Option<Subscription>, DomainError>;
    async fn insert(&self, subscription: &Subscription) -> Result<(), DomainError>;
}

pub trait SubscriptionIdGenerator: Send + Sync {
    fn generate(&self) -> SubscriptionId;
}

/// Outbound port for RADIUS ACL provisioning.
#[async_trait]
pub trait RadiusProvisioner: Send + Sync {
    async fn provision(&self, user_id: &UserId, subscription_id: &str) -> Result<(), DomainError>;
    async fn deprovision(&self, subscription_id: &str) -> Result<(), DomainError>;
}

/// Outbound port for WireGuard peer provisioning.
#[async_trait]
pub trait VpnProvisioner: Send + Sync {
    async fn provision(&self, user_id: &UserId) -> Result<String, DomainError>;
    async fn deprovision(&self, peer_id: &str) -> Result<(), DomainError>;
}

/// Null object for tests and local development.
pub struct NoOpEventPublisher;

impl EventPublisher for NoOpEventPublisher {
    fn publish(&self, _event: DomainEvent) {}
}

/// A shared handle bundle used by the composition root and HTTP state.
#[derive(Clone)]
pub struct UseCases {
    pub register_user: Arc<crate::application::use_cases::register_user::RegisterUser>,
    pub list_users: Arc<crate::application::use_cases::list_users::ListUsers>,
    pub redeem_voucher: Arc<crate::application::use_cases::redeem_voucher::RedeemVoucher>,
}
