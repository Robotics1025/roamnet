//! Identity and access value objects. Cryptographic formats stay in infrastructure.

use crate::domain::error::DomainError;
use crate::domain::user::{UserId, UserRole};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Access,
    Refresh,
}

impl TokenKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Access => "access",
            Self::Refresh => "refresh",
        }
    }
}

/// Verified token claims returned by the token adapter. `jti` identifies refresh sessions.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenClaims {
    pub subject: UserId,
    pub role: UserRole,
    pub kind: TokenKind,
    pub issued_at: u64,
    pub expires_at: u64,
    pub token_id: String,
}

/// Server-side state for one refresh-token family. Raw bearer tokens are never stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RefreshSession {
    id: String,
    user_id: UserId,
    role: UserRole,
    expires_at: u64,
    revoked: bool,
}

impl RefreshSession {
    pub fn new(
        id: impl Into<String>,
        user_id: UserId,
        role: UserRole,
        expires_at: u64,
    ) -> Result<Self, DomainError> {
        let id = id.into();
        if id.trim().is_empty() || expires_at == 0 {
            return Err(DomainError::Unauthorized("invalid refresh session".into()));
        }
        Ok(Self {
            id,
            user_id,
            role,
            expires_at,
            revoked: false,
        })
    }

    pub fn id(&self) -> &str {
        &self.id
    }
    pub fn user_id(&self) -> &UserId {
        &self.user_id
    }
    pub fn role(&self) -> UserRole {
        self.role
    }
    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }
    pub fn is_revoked(&self) -> bool {
        self.revoked
    }

    pub fn revoke(&mut self) {
        self.revoked = true;
    }
}
