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

    #[error("invalid voucher code: {0}")]
    InvalidVoucherCode(String),

    #[error("voucher not found: {0}")]
    VoucherNotFound(String),

    #[error("voucher already redeemed: {0}")]
    VoucherAlreadyRedeemed(String),

    #[error("voucher expired: {0}")]
    VoucherExpired(String),

    #[error("invalid subscription")]
    InvalidSubscription,

    #[error("persistence failure: {0}")]
    Persistence(String),
}
