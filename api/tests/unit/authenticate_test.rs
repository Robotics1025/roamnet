//! Authentication regression tests shared by the `use_cases` integration target.

use std::sync::Arc;

use roamnet_api::application::ports::{
    CredentialRepository, EventPublisher, PasswordHasher, RefreshSessionRepository, TokenService,
    UserRepository,
};
use roamnet_api::application::use_cases::authenticate::{Authenticate, AuthenticateCommand};
use roamnet_api::application::use_cases::register_user::{RegisterUser, RegisterUserCommand};
use roamnet_api::domain::error::DomainError;
use roamnet_api::infrastructure::adapters::in_memory::{
    InMemoryCredentialRepository, InMemoryRefreshSessionRepository, InMemoryUserRepository,
    RecordingEventPublisher, SequentialIdGenerator,
};
use roamnet_api::infrastructure::adapters::security::{Argon2PasswordHasher, JwtTokenService};

#[tokio::test]
async fn authenticate_rejects_an_incorrect_password() {
    let users: Arc<dyn UserRepository> = Arc::new(InMemoryUserRepository::default());
    let credentials: Arc<dyn CredentialRepository> =
        Arc::new(InMemoryCredentialRepository::default());
    let password_hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2PasswordHasher);
    let events: Arc<dyn EventPublisher> = Arc::new(RecordingEventPublisher::default());
    let register = RegisterUser::new(
        users.clone(),
        credentials.clone(),
        password_hasher.clone(),
        Arc::new(SequentialIdGenerator::default()),
        events,
    );
    register
        .execute(RegisterUserCommand {
            email: "alice@example.com".into(),
            display_name: "Alice".into(),
            password: "secret123".into(),
        })
        .await
        .unwrap();

    let tokens: Arc<dyn TokenService> = Arc::new(
        JwtTokenService::new("test-jwt-secret-at-least-32-bytes-long", 900, 86_400).unwrap(),
    );
    let sessions: Arc<dyn RefreshSessionRepository> =
        Arc::new(InMemoryRefreshSessionRepository::default());
    let authenticate = Authenticate::new(users, credentials, password_hasher, tokens, sessions);

    let result = authenticate
        .execute(AuthenticateCommand {
            email: "alice@example.com".into(),
            password: "wrongpassword".into(),
        })
        .await;
    assert!(matches!(result, Err(DomainError::InvalidCredentials)));
}
