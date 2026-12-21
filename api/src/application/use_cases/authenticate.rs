//! Authentication use case — one business action.
//! Depends only on domain types and ports, never on SQLx or Axum.

use std::sync::Arc;

use crate::application::ports::{EventPublisher, IdGenerator, UserRepository};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, User, UserId};

#[derive(Debug, Clone)]
pub struct AuthenticateCommand {
    pub email: String,
    pub password: String,
}

/// One business action = one application service.
/// It depends only on domain types and ports, never on SQLx or Axum.
pub struct Authenticate {
    users: Arc<dyn UserRepository>,
    ids: Arc<dyn IdGenerator>,
    events: Arc<dyn EventPublisher>,
}

impl Authenticate {
    pub fn new(
        users: Arc<dyn UserRepository>,
        ids: Arc<dyn IdGenerator>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self { users, ids, events }
    }

    pub async fn execute(&self, cmd: AuthenticateCommand) -> Result<UserId, DomainError> {
        let email = Email::new(&cmd.email)?;
        let user = self.users.find_by_email(&email).await?.ok_or_else(|| DomainError::UserNotFound(cmd.email.clone()))?;

        // TODO: In phase 2 we add Argon2 password verification here.
        // For now we accept any password if the user exists,
        // so the test can compile and run.
        // Real implementation will verify Argon2 hash.

        // Emit no domain event for authentication itself;
        // access-provisioning events come from the provisioning saga.
        Ok(user.id().clone())
    }
}
