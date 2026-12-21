//! Use-case tests with in-memory fakes. No DB, no network, no clock.

use std::sync::Mutex;

use async_trait::async_trait;
use roamnet_api::application::ports::{EventPublisher, IdGenerator, UserRepository};
use roamnet_api::application::use_cases::register_user::{RegisterUser, RegisterUserCommand};
use roamnet_api::domain::error::DomainError;
use roamnet_api::domain::events::DomainEvent;
use roamnet_api::domain::user::{Email, User, UserId};

#[derive(Default)]
struct FakeRepo {
    users: Mutex<Vec<User>>,
}

#[async_trait]
impl UserRepository for FakeRepo {
    async fn insert(&self, user: &User) -> Result<(), DomainError> {
        self.users.lock().unwrap().push(user.clone());
        Ok(())
    }
    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError> {
        Ok(self.users.lock().unwrap().iter().find(|u| u.email() == email).cloned())
    }
    async fn all(&self) -> Result<Vec<User>, DomainError> {
        Ok(self.users.lock().unwrap().clone())
    }
}

struct FixedIds;
impl IdGenerator for FixedIds {
    fn generate(&self) -> UserId {
        UserId::new("usr-test")
    }
}

#[derive(Default)]
struct RecordingEvents {
    events: Mutex<Vec<DomainEvent>>,
}
impl EventPublisher for RecordingEvents {
    fn publish(&self, event: DomainEvent) {
        self.events.lock().unwrap().push(event);
    }
}

#[tokio::test]
async fn registers_user_and_publishes_event() {
    let repo = std::sync::Arc::new(FakeRepo::default());
    let events = std::sync::Arc::new(RecordingEvents::default());
    let uc = RegisterUser::new(repo.clone(), std::sync::Arc::new(FixedIds), events.clone());

    let id = uc
        .execute(RegisterUserCommand {
            email: "User@Example.com".into(),
            display_name: "Test User".into(),
        })
        .await
        .unwrap();
    assert_eq!(id.as_str(), "usr-test");
    assert_eq!(repo.all().await.unwrap().len(), 1);
    assert_eq!(events.events.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn rejects_duplicate_email() {
    let repo = std::sync::Arc::new(FakeRepo::default());
    let uc = RegisterUser::new(
        repo,
        std::sync::Arc::new(FixedIds),
        std::sync::Arc::new(RecordingEvents::default()),
    );
    let cmd = RegisterUserCommand {
        email: "a@b.com".into(),
        display_name: "A".into(),
    };
    uc.execute(cmd.clone()).await.unwrap();
    assert!(matches!(
        uc.execute(cmd).await,
        Err(DomainError::UserAlreadyExists(_))
    ));
}
