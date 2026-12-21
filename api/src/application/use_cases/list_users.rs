use std::sync::Arc;

use crate::application::ports::UserRepository;
use crate::domain::error::DomainError;
use crate::domain::user::User;

/// Read path kept separate from the write path (CQRS-lite).
pub struct ListUsers {
    users: Arc<dyn UserRepository>,
}

impl ListUsers {
    pub fn new(users: Arc<dyn UserRepository>) -> Self {
        Self { users }
    }

    pub async fn execute(&self) -> Result<Vec<User>, DomainError> {
        self.users.all().await
    }
}
