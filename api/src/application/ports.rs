//! Ports: interfaces owned by the application layer.
//! Infrastructure implements these; use cases depend only on these.

use std::sync::Arc;

use async_trait::async_trait;

use crate::domain::auth::{RefreshSession, TokenClaims, TokenKind};
use crate::domain::billing::payment::{Payment, PaymentId};
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::billing::subscription::{Subscription, SubscriptionId};
use crate::domain::edge::{RouterHeartbeat, RouterId, RouterRecord, RouterTelemetry};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::usage::{AccountingSession, Page, PageRequest, SessionId, SessionStatus};
use crate::domain::user::{Email, PasswordCredential, User, UserId, UserRole};

/// Driving-side port for user persistence.
#[async_trait]
pub trait UserRepository: Send + Sync {
    async fn insert(&self, user: &User) -> Result<(), DomainError>;
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError>;
    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError>;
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
    async fn find_by_user_id(
        &self,
        user_id: &UserId,
    ) -> Result<Option<PasswordCredential>, DomainError>;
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
    async fn verify(
        &self,
        token: &str,
        expected_kind: TokenKind,
    ) -> Result<TokenClaims, DomainError>;
}

/// Persistence port for revocable, rotating refresh-token sessions.
#[async_trait]
pub trait RefreshSessionRepository: Send + Sync {
    async fn insert(&self, session: &RefreshSession) -> Result<(), DomainError>;
    async fn find_by_id(&self, id: &str) -> Result<Option<RefreshSession>, DomainError>;
    /// Atomically marks the session revoked; returns false if missing/already consumed.
    async fn revoke(&self, id: &str) -> Result<bool, DomainError>;
}

/// One-time passcode issued by an OTP provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IssuedOtp {
    pub phone: String,
    pub code: String,
    pub expires_at: u64,
    pub otp_token: String,
}

/// Verifies a one-time passcode delivered to a customer's phone.
#[async_trait]
pub trait OtpService: Send + Sync {
    async fn request(&self, phone: &str) -> Result<IssuedOtp, DomainError>;
    async fn verify(&self, phone: &str, code: &str, otp_token: &str) -> Result<(), DomainError>;
}

/// Verifies a server-signed or provider-confirmed payment token before activating a subscription.
#[async_trait]
pub trait PaymentVerifier: Send + Sync {
    async fn verify(
        &self,
        token: &str,
        amount_cents: u64,
        currency: &str,
    ) -> Result<String, DomainError>;
}

#[async_trait]
pub trait PlanRepository: Send + Sync {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError>;
    async fn insert(&self, plan: &Plan) -> Result<(), DomainError>;
    async fn save(&self, plan: &Plan) -> Result<(), DomainError>;
    async fn delete(&self, id: &PlanId) -> Result<bool, DomainError>;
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
    async fn find_by_id(
        &self,
        router_id: &RouterId,
    ) -> Result<Option<RouterHeartbeat>, DomainError>;
    async fn all(&self) -> Result<Vec<RouterHeartbeat>, DomainError>;
}

/// Admin-registered provider router inventory & telemetry state.
#[async_trait]
pub trait RouterRepository: Send + Sync {
    async fn insert(&self, router: &RouterRecord) -> Result<(), DomainError>;
    async fn save(&self, router: &RouterRecord) -> Result<(), DomainError>;
    async fn find_by_id(&self, router_id: &RouterId) -> Result<Option<RouterRecord>, DomainError>;
    async fn all(&self) -> Result<Vec<RouterRecord>, DomainError>;
    async fn record_telemetry(&self, telemetry: &RouterTelemetry) -> Result<(), DomainError>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RouterBootstrapScript {
    pub router_id: String,
    pub script: String,
}

/// Generates vendor-specific onboarding configuration (e.g. RouterOS `.rsc`) for a router.
pub trait RouterBootstrapGenerator: Send + Sync {
    fn generate(&self, router: &RouterRecord) -> Result<RouterBootstrapScript, DomainError>;
}

/// Query-side port for paginated accounting sessions.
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

/// Outbound command port; production implementations send a Disconnect-Request.
#[async_trait]
pub trait SessionDisconnecter: Send + Sync {
    async fn disconnect(&self, session: &AccountingSession) -> Result<(), DomainError>;
}

#[async_trait]
pub trait SubscriptionRepository: Send + Sync {
    async fn find_by_id(&self, id: &SubscriptionId) -> Result<Option<Subscription>, DomainError>;
    async fn find_active_by_user(&self, user_id: &str)
    -> Result<Option<Subscription>, DomainError>;
    async fn find_by_payment_reference(
        &self,
        reference: &str,
    ) -> Result<Option<Subscription>, DomainError>;
    async fn find_by_user_and_plan(
        &self,
        user_id: &str,
        plan_id: &PlanId,
    ) -> Result<Option<Subscription>, DomainError>;
    async fn insert(&self, subscription: &Subscription) -> Result<(), DomainError>;
    async fn save(&self, subscription: &Subscription) -> Result<(), DomainError>;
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
    async fn apply_provisioning(
        &self,
        command: &AgentProvisioningCommand,
    ) -> Result<(), DomainError>;
    async fn revoke_provisioning(&self, command: &AgentRevokeCommand) -> Result<(), DomainError>;
}

/// Complete router-side desired state; the API never asks an agent to invent credentials.
#[derive(Debug, Clone)]
pub struct AgentProvisioningCommand {
    pub router_id: String,
    pub user_id: String,
    pub subscription_id: String,
    pub hotspot_username: String,
    pub hotspot_password: String,
    pub hotspot_profile: String,
    pub queue_target: String,
    pub queue_max_limit: String,
    pub vpn_source: String,
}

#[derive(Debug, Clone)]
pub struct AgentRevokeCommand {
    pub router_id: String,
    pub subscription_id: String,
    pub hotspot_username: String,
    pub queue_target: String,
    pub vpn_source: String,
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
    pub refresh_authentication:
        Arc<crate::application::use_cases::authenticate::RefreshAuthentication>,
    pub list_users: Arc<crate::application::use_cases::list_users::ListUsers>,
    pub get_customer_details:
        Arc<crate::application::use_cases::get_customer_details::GetCustomerDetails>,
    pub list_plans: Arc<crate::application::use_cases::list_plans::ListPlans>,
    pub create_plan: Arc<crate::application::use_cases::create_plan::CreatePlan>,
    pub update_plan: Arc<crate::application::use_cases::update_plan::UpdatePlan>,
    pub delete_plan: Arc<crate::application::use_cases::update_plan::DeletePlan>,
    pub purchase_subscription:
        Arc<crate::application::use_cases::purchase_subscription::PurchaseSubscription>,
    pub list_payments: Arc<crate::application::use_cases::list_payments::ListPayments>,
    pub record_payment: Arc<crate::application::use_cases::record_payment::RecordPayment>,
    pub record_heartbeat: Arc<crate::application::use_cases::record_heartbeat::RecordHeartbeat>,
    pub list_routers: Arc<crate::application::use_cases::record_heartbeat::ListRouters>,
    pub register_router: Arc<crate::application::use_cases::record_heartbeat::RegisterRouter>,
    pub generate_router_bootstrap:
        Arc<crate::application::use_cases::generate_router_bootstrap::GenerateRouterBootstrap>,
    pub list_sessions: Arc<crate::application::use_cases::list_sessions::ListSessions>,
    pub disconnect_session:
        Arc<crate::application::use_cases::disconnect_session::DisconnectSession>,
    pub provision_network_access:
        Arc<crate::application::use_cases::provision_network_access::ProvisionNetworkAccess>,
    pub provision_vpn: Arc<crate::application::use_cases::provision_vpn::ProvisionVpn>,
    pub connect_vpn: Arc<crate::application::use_cases::connect_vpn::ConnectVpn>,
}
