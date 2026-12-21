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

    #[error("persistence failure: {0}")]
    Persistence(String),
}
