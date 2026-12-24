//! Login use case. Passwords and token formats are delegated to security ports.

use std::sync::Arc;

use crate::application::ports::TokenPair;
use crate::application::ports::{
    CredentialRepository, PasswordHasher, RefreshSessionRepository, TokenService, UserRepository,
};
use crate::domain::auth::TokenKind;
use crate::domain::error::DomainError;
use crate::domain::user::Email;

#[derive(Debug, Clone)]
pub struct AuthenticateCommand {
    pub email: String,
    pub password: String,
}

pub struct Authenticate {
    users: Arc<dyn UserRepository>,
    credentials: Arc<dyn CredentialRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn TokenService>,
    sessions: Arc<dyn RefreshSessionRepository>,
}

impl Authenticate {
    pub fn new(
        users: Arc<dyn UserRepository>,
        credentials: Arc<dyn CredentialRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn TokenService>,
        sessions: Arc<dyn RefreshSessionRepository>,
    ) -> Self {
        Self {
            users,
            credentials,
            password_hasher,
            tokens,
            sessions,
        }
    }

    pub async fn execute(&self, cmd: AuthenticateCommand) -> Result<TokenPair, DomainError> {
        let email = Email::new(&cmd.email).map_err(|_| DomainError::InvalidCredentials)?;
        let user = self
            .users
            .find_by_email(&email)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;
        let credential = self
            .credentials
            .find_by_user_id(user.id())
            .await?
            .ok_or(DomainError::InvalidCredentials)?;
        if !self
            .password_hasher
            .verify(&cmd.password, credential.password_hash())
            .await?
        {
            return Err(DomainError::InvalidCredentials);
        }

        let issued = self.tokens.issue(user.id(), credential.role()).await?;
        self.sessions.insert(&issued.refresh_session).await?;
        Ok(issued.pair)
    }
}

/// Validates a refresh JWT against its persisted session and rotates it exactly once.
pub struct RefreshAuthentication {
    tokens: Arc<dyn TokenService>,
    sessions: Arc<dyn RefreshSessionRepository>,
}

impl RefreshAuthentication {
    pub fn new(tokens: Arc<dyn TokenService>, sessions: Arc<dyn RefreshSessionRepository>) -> Self {
        Self { tokens, sessions }
    }

    pub async fn execute(&self, refresh_token: &str) -> Result<TokenPair, DomainError> {
        let claims = self
            .tokens
            .verify(refresh_token, TokenKind::Refresh)
            .await?;
        let session = self
            .sessions
            .find_by_id(&claims.token_id)
            .await?
            .ok_or(DomainError::InvalidCredentials)?;
        if session.is_revoked()
            || session.expires_at() != claims.expires_at
            || session.user_id() != &claims.subject
            || session.role() != claims.role
        {
            return Err(DomainError::InvalidCredentials);
        }
        if !self.sessions.revoke(session.id()).await? {
            return Err(DomainError::InvalidCredentials);
        }
        let issued = self.tokens.issue(session.user_id(), session.role()).await?;
        self.sessions.insert(&issued.refresh_session).await?;
        Ok(issued.pair)
    }
}
