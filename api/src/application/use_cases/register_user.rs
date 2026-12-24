use std::sync::Arc;

use crate::application::ports::{
    CredentialRepository, EventPublisher, IdGenerator, PasswordHasher, UserRepository,
};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, PasswordCredential, User, UserId, UserRole};

#[derive(Debug, Clone)]
pub struct RegisterUserCommand {
    pub email: String,
    pub display_name: String,
    pub password: String,
}

/// Registers an ordinary customer. Elevated roles are assigned only by trusted administration.
pub struct RegisterUser {
    users: Arc<dyn UserRepository>,
    credentials: Arc<dyn CredentialRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
    ids: Arc<dyn IdGenerator>,
    events: Arc<dyn EventPublisher>,
}

impl RegisterUser {
    pub fn new(
        users: Arc<dyn UserRepository>,
        credentials: Arc<dyn CredentialRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        ids: Arc<dyn IdGenerator>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            users,
            credentials,
            password_hasher,
            ids,
            events,
        }
    }

    pub async fn execute(&self, cmd: RegisterUserCommand) -> Result<UserId, DomainError> {
        let email = Email::new(&cmd.email)?;
        if self.users.find_by_email(&email).await?.is_some() {
            return Err(DomainError::UserAlreadyExists(cmd.email));
        }
        if cmd.password.len() < 8 || cmd.password.len() > 1024 {
            return Err(DomainError::Unauthorized(
                "password must be between 8 and 1024 bytes".into(),
            ));
        }

        let id = self.ids.generate();
        let user = User::new(id.clone(), email.clone(), cmd.display_name)?;
        let password_hash = self.password_hasher.hash(&cmd.password).await?;
        let credential = PasswordCredential::new(id.clone(), password_hash, UserRole::Customer)?;

        self.users.insert(&user).await?;
        if let Err(error) = self.credentials.insert(&credential).await {
            // Compensate for adapters that cannot provide a cross-repository transaction.
            // UserRepository deliberately has no delete operation; implementations should make
            // registration atomic when backed by a database transaction.
            return Err(error);
        }
        self.events.publish(DomainEvent::UserRegistered {
            user_id: id.as_str().to_string(),
            email: email.as_str().to_string(),
        });
        Ok(id)
    }
}
