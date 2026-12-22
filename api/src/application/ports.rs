//! Ports: interfaces owned by the application layer.
//! Infrastructure implements these; use cases depend only on these.

use std::sync::Arc;

use async_trait::async_trait;

use crate::domain::auth::{RefreshSession, TokenClaims, TokenKind};
use crate::domain::billing::payment::{Payment, PaymentId};
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::billing::subscription::{Subscription, SubscriptionId};
use crate::domain::billing::voucher::{Voucher, VoucherCode};
use crate::domain::edge::{RouterHeartbeat, RouterId};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, PasswordCredential, User, UserId, UserRole};
use crate::domain::usage::{AccountingSession, Page, PageRequest, SessionId, SessionStatus};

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

/// Hashes and verifies passwords at the security adapter boundary.
#[async_trait]
pub trait PasswordHasher: Send + Sync {
    async fn hash(&self, password: &str) -> Result<String, DomainError>;
    async fn verify(&self, password: &str, encoded_hash: &str) -> Result<bool, DomainError>;
}

/// Stores identity credentials and roles independently of the User aggregate.
#[async_trait]
pub trait CredentialRepository: Send + Sync {
    async fn insert(&self, credential: &PasswordCredential) -> Result<(), DomainError>;
    async fn find_by_user_id(&self, user_id: &UserId) -> Result<Option<PasswordCredential>, DomainError>;
}

/// Plain data returned to the application after a successful token issuance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in_seconds: u64,
}

/// A token pair plus server-side state for its refresh token.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedTokens {
    pub pair: TokenPair,
    pub refresh_session: RefreshSession,
}

/// Issues and verifies access/refresh tokens without exposing JWT details to use cases.
#[async_trait]
pub trait TokenService: Send + Sync {
    async fn issue(&self, user_id: &UserId, role: UserRole) -> Result<IssuedTokens, DomainError>;
    async fn verify(&self, token: &str, expected_kind: TokenKind) -> Result<TokenClaims, DomainError>;
}

/// Persistence port for revocable, rotating refresh-token sessions.
#[async_trait]
pub trait RefreshSessionRepository: Send + Sync {
    async fn insert(&self, session: &RefreshSession) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &str) -> Result<Option<RefreshSession>, DomainError>;
    /// Atomically marks the session revoked; returns false if missing/already consumed.
    async fn revoke(&self, id: &str) -> Result<bool, DomainError>;
}

#[async_trait]
pub trait VoucherRepository: Send + Sync {
    async fn find_by_code(&self, code: &VoucherCode) -> Result<Option<Voucher>, DomainError>;
    async fn save(&self, voucher: &Voucher) -> Result<(), DomainError>;
    async fn all(&self) -> Result<Vec<Voucher>, DomainError>;
}

#[async_trait]
pub trait PlanRepository: Send + Sync {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError>;
    async fn all(&self) -> Result<Vec<Plan>, DomainError>;
}

#[async_trait]
pub trait PaymentRepository: Send + Sync {
    async fn find_by_reference(&self, reference: &str) -> Result<Option<Payment>, DomainError>;
    async fn insert(&self, payment: &Payment) -> Result<(), DomainError>;
    async fn all(&self) -> Result<Vec<Payment>, DomainError>;
}

pub trait PaymentIdGenerator: Send + Sync {
    fn generate(&self) -> PaymentId;
}

#[async_trait]
pub trait RouterHeartbeatRepository: Send + Sync {
    async fn upsert(&self, heartbeat: &RouterHeartbeat) -> Result<(), DomainError>;
    async fn find_by_id(&self, router_id: &RouterId) -> Result<Option<RouterHeartbeat>, DomainError>;
    async fn all(&self) -> Result<Vec<RouterHeartbeat>, DomainError>;
}

/// Query-side port for paginated accounting sessions (typically backed by radacct).
#[async_trait]
pub trait SessionQueryPort: Send + Sync {
    async fn list_sessions(
        &self,
        page: PageRequest,
        status: Option<SessionStatus>,
    ) -> Result<Page<AccountingSession>, DomainError>;
}

/// Repository port used by session lifecycle use cases.
#[async_trait]
pub trait SessionRepository: Send + Sync {
    async fn find_session(&self, id: &SessionId) -> Result<Option<AccountingSession>, DomainError>;
}

/// Outbound command port; production implementations send a RADIUS Disconnect-Request (CoA/DM).
#[async_trait]
pub trait SessionDisconnecter: Send + Sync {
    async fn disconnect(&self, session: &AccountingSession) -> Result<(), DomainError>;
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

/// Outbound port for dispatching idempotent commands to a site's Go edge agent.
#[async_trait]
pub trait AgentClient: Send + Sync {
    async fn apply_provisioning(&self, user_id: &UserId, subscription_id: &str) -> Result<(), DomainError>;
    async fn revoke_provisioning(&self, subscription_id: &str) -> Result<(), DomainError>;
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
    pub authenticate: Arc<crate::application::use_cases::authenticate::Authenticate>,
    pub refresh_authentication: Arc<crate::application::use_cases::authenticate::RefreshAuthentication>,
    pub list_users: Arc<crate::application::use_cases::list_users::ListUsers>,
    pub list_plans: Arc<crate::application::use_cases::list_plans::ListPlans>,
    pub list_vouchers: Arc<crate::application::use_cases::list_vouchers::ListVouchers>,
    pub redeem_voucher: Arc<crate::application::use_cases::redeem_voucher::RedeemVoucher>,
    pub record_payment: Arc<crate::application::use_cases::record_payment::RecordPayment>,
    pub record_heartbeat: Arc<crate::application::use_cases::record_heartbeat::RecordHeartbeat>,
    pub list_routers: Arc<crate::application::use_cases::record_heartbeat::ListRouters>,
    pub list_sessions: Arc<crate::application::use_cases::list_sessions::ListSessions>,
    pub disconnect_session: Arc<crate::application::use_cases::disconnect_session::DisconnectSession>,
}
