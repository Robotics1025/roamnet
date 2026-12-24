//! Use-case tests with in-memory adapters. No DB or network required.

#[path = "unit/authenticate_test.rs"]
mod authenticate_regressions;

use std::sync::Arc;

use roamnet_api::application::ports::{
    CredentialRepository, EventPublisher, IdGenerator, PasswordHasher, RefreshSessionRepository,
    TokenService, UserRepository,
};
use roamnet_api::application::use_cases::authenticate::{Authenticate, AuthenticateCommand};
use roamnet_api::application::use_cases::register_user::{RegisterUser, RegisterUserCommand};
use roamnet_api::domain::error::DomainError;
use roamnet_api::infrastructure::adapters::in_memory::{
    InMemoryCredentialRepository, InMemoryRefreshSessionRepository, InMemoryUserRepository,
    RecordingEventPublisher, SequentialIdGenerator,
};
use roamnet_api::infrastructure::adapters::security::{Argon2PasswordHasher, JwtTokenService};

fn registration() -> (
    Arc<dyn UserRepository>,
    Arc<dyn CredentialRepository>,
    Arc<dyn PasswordHasher>,
    Arc<dyn IdGenerator>,
    Arc<dyn EventPublisher>,
) {
    (
        Arc::new(InMemoryUserRepository::default()),
        Arc::new(InMemoryCredentialRepository::default()),
        Arc::new(Argon2PasswordHasher),
        Arc::new(SequentialIdGenerator::default()),
        Arc::new(RecordingEventPublisher::default()),
    )
}

#[tokio::test]
async fn registers_user_and_publishes_event() {
    let (users, credentials, hasher, ids, events) = registration();
    let use_case = RegisterUser::new(users.clone(), credentials, hasher, ids, events);
    let id = use_case
        .execute(RegisterUserCommand {
            email: "User@Example.com".into(),
            display_name: "Test User".into(),
            password: "secure-password".into(),
        })
        .await
        .unwrap();
    assert_eq!(id.as_str(), "usr-1");
    assert_eq!(users.all().await.unwrap().len(), 1);
}

#[tokio::test]
async fn rejects_duplicate_email() {
    let (users, credentials, hasher, ids, events) = registration();
    let use_case = RegisterUser::new(users, credentials, hasher, ids, events);
    let command = RegisterUserCommand {
        email: "a@b.com".into(),
        display_name: "A".into(),
        password: "secure-password".into(),
    };
    use_case.execute(command.clone()).await.unwrap();
    assert!(matches!(
        use_case.execute(command).await,
        Err(DomainError::UserAlreadyExists(_))
    ));
}

#[tokio::test]
async fn authenticate_succeeds_with_valid_credentials() {
    let (users, credentials, hasher, ids, events) = registration();
    RegisterUser::new(
        users.clone(),
        credentials.clone(),
        hasher.clone(),
        ids,
        events,
    )
    .execute(RegisterUserCommand {
        email: "alice@example.com".into(),
        display_name: "Alice".into(),
        password: "secret123".into(),
    })
    .await
    .unwrap();
    let sessions: Arc<dyn RefreshSessionRepository> =
        Arc::new(InMemoryRefreshSessionRepository::default());
    let tokens: Arc<dyn TokenService> = Arc::new(
        JwtTokenService::new(b"test-secret-that-is-long-enough-for-hmac", 900, 86_400).unwrap(),
    );
    let use_case = Authenticate::new(users, credentials, hasher, tokens, sessions);
    let result = use_case
        .execute(AuthenticateCommand {
            email: "alice@example.com".into(),
            password: "secret123".into(),
        })
        .await
        .unwrap();
    assert!(!result.access_token.is_empty());
    assert!(!result.refresh_token.is_empty());
}

#[tokio::test]
async fn authenticate_fails_with_unknown_email() {
    let (users, credentials, hasher, _, _) = registration();
    let sessions: Arc<dyn RefreshSessionRepository> =
        Arc::new(InMemoryRefreshSessionRepository::default());
    let tokens: Arc<dyn TokenService> = Arc::new(
        JwtTokenService::new(b"test-secret-that-is-long-enough-for-hmac", 900, 86_400).unwrap(),
    );
    let use_case = Authenticate::new(users, credentials, hasher, tokens, sessions);
    let result = use_case
        .execute(AuthenticateCommand {
            email: "nobody@example.com".into(),
            password: "secret123".into(),
        })
        .await;
    assert!(matches!(result, Err(DomainError::InvalidCredentials)));
}
