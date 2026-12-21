//! Swap this adapter for SQLx/PostgreSQL without touching domain or use cases.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::{EventPublisher, IdGenerator, UserRepository};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, User, UserId};

#[derive(Default)]
pub struct InMemoryUserRepository {
    users: Mutex<Vec<User>>,
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn insert(&self, user: &User) -> Result<(), DomainError> {
        let mut users = self.users.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        if users.iter().any(|u| u.email() == user.email()) {
            return Err(DomainError::UserAlreadyExists(user.email().as_str().to_string()));
        }
        users.push(user.clone());
        Ok(())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(users.iter().find(|u| u.email() == email).cloned())
    }

    async fn all(&self) -> Result<Vec<User>, DomainError> {
        let users = self.users.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(users.clone())
    }
}

pub struct SequentialIdGenerator {
    next: AtomicU64,
}

impl Default for SequentialIdGenerator {
    fn default() -> Self {
        Self {
            next: AtomicU64::new(1),
        }
    }
}

impl IdGenerator for SequentialIdGenerator {
    fn generate(&self) -> UserId {
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        UserId::new(format!("usr-{n}"))
    }
}

#[derive(Default)]
pub struct RecordingEventPublisher {
    events: Mutex<Vec<DomainEvent>>,
}

impl EventPublisher for RecordingEventPublisher {
    fn publish(&self, event: DomainEvent) {
        if let Ok(mut events) = self.events.lock() {
            events.push(event);
        }
    }
}

impl RecordingEventPublisher {
    pub fn snapshot(&self) -> Vec<DomainEvent> {
        self.events.lock().map(|e| e.clone()).unwrap_or_default()
    }
}
