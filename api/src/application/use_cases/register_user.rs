use std::sync::Arc;

use crate::application::ports::{EventPublisher, IdGenerator, UserRepository};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, User, UserId};

#[derive(Debug, Clone)]
pub struct RegisterUserCommand {
    pub email: String,
    pub display_name: String,
}

/// One business action = one application service.
/// It depends only on domain types and ports, never on SQLx or Axum.
pub struct RegisterUser {
    users: Arc<dyn UserRepository>,
    ids: Arc<dyn IdGenerator>,
    events: Arc<dyn EventPublisher>,
}

impl RegisterUser {
    pub fn new(
        users: Arc<dyn UserRepository>,
        ids: Arc<dyn IdGenerator>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self { users, ids, events }
    }

    pub async fn execute(&self, cmd: RegisterUserCommand) -> Result<UserId, DomainError> {
        let email = Email::new(&cmd.email)?;
        if self.users.find_by_email(&email).await?.is_some() {
            return Err(DomainError::UserAlreadyExists(cmd.email));
        }
        let id = self.ids.generate();
        let user = User::new(id.clone(), email.clone(), cmd.display_name)?;
        self.users.insert(&user).await?;
        self.events.publish(DomainEvent::UserRegistered {
            user_id: id.as_str().to_string(),
            email: email.as_str().to_string(),
        });
        Ok(id)
    }
}
