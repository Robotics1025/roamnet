use thiserror::Error;

/// Typed business errors. The HTTP layer maps these to problem details.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum DomainError {
    #[error("invalid email: {0}")]
    InvalidEmail(String),

    #[error("invalid display name")]
    InvalidDisplayName,

    #[error("user already exists: {0}")]
    UserAlreadyExists(String),

    #[error("user not found: {0}")]
    UserNotFound(String),

    #[error("invalid plan")]
    InvalidPlan,

    #[error("plan not found: {0}")]
    PlanNotFound(String),

    #[error("plan is not active: {0}")]
    PlanInactive(String),

    #[error("already provisioned: {0}")]
    AlreadyProvisioned(String),

    #[error("invalid subscription")]
    InvalidSubscription,

    #[error("subscription not found: {0}")]
    SubscriptionNotFound(String),

    #[error("subscription exhausted: {0}")]
    SubscriptionExhausted(String),

    #[error("subscription expired: {0}")]
    SubscriptionExpired(String),

    #[error("no healthy exit router available")]
    NoHealthyExitRouter,

    #[error("router not found: {0}")]
    RouterNotFound(String),

    #[error("invalid payment: {0}")]
    InvalidPayment(String),

    #[error("invalid router heartbeat: {0}")]
    InvalidRouterHeartbeat(String),

    #[error("invalid usage record: {0}")]
    InvalidUsage(String),

    #[error("invalid session: {0}")]
    InvalidSession(String),

    #[error("invalid session status: {0}")]
    InvalidSessionStatus(String),

    #[error("invalid pagination: {0}")]
    InvalidPagination(String),

    #[error("session not found: {0}")]
    SessionNotFound(String),

    #[error("session is not active: {0}")]
    SessionNotActive(String),

    #[error("session disconnect failed: {0}")]
    DisconnectFailed(String),

    #[error("unauthorized: {0}")]
    Unauthorized(String),

    #[error("invalid credentials")]
    InvalidCredentials,

    #[error("persistence failure: {0}")]
    Persistence(String),

    #[error("not configured: {0}")]
    NotConfigured(String),
}
