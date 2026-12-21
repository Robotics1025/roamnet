//! Ports: interfaces owned by the application layer.
//! Infrastructure implements these; use cases depend only on these.

use std::sync::Arc;

use async_trait::async_trait;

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
}
