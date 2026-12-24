//! Cryptographic adapters. These implementations are deliberately outside the application layer.

use argon2::password_hash::{PasswordHash, SaltString, rand_core::OsRng};
use argon2::{Argon2, PasswordHasher as ArgonPasswordHasher, PasswordVerifier};
use async_trait::async_trait;
use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::application::ports::{IssuedTokens, PasswordHasher, TokenPair, TokenService};
use crate::domain::auth::{RefreshSession, TokenClaims, TokenKind};
use crate::domain::error::DomainError;
use crate::domain::user::{UserId, UserRole};

const JWT_ISSUER: &str = "roamnet-api";

#[derive(Default)]
pub struct Argon2PasswordHasher;

#[async_trait]
impl PasswordHasher for Argon2PasswordHasher {
    async fn hash(&self, password: &str) -> Result<String, DomainError> {
        let password = password.to_owned();
        tokio::task::spawn_blocking(move || {
            let salt = SaltString::generate(&mut OsRng);
            Argon2::default()
                .hash_password(password.as_bytes(), &salt)
                .map(|hash| hash.to_string())
                .map_err(|_| DomainError::Persistence("password hashing failed".into()))
        })
        .await
        .map_err(|_| DomainError::Persistence("password hashing task failed".into()))?
    }

    async fn verify(&self, password: &str, encoded_hash: &str) -> Result<bool, DomainError> {
        let password = password.to_owned();
        let encoded_hash = encoded_hash.to_owned();
        tokio::task::spawn_blocking(move || {
            let parsed = match PasswordHash::new(&encoded_hash) {
                Ok(hash) => hash,
                Err(_) => return Ok(false),
            };
            Ok(Argon2::default()
                .verify_password(password.as_bytes(), &parsed)
                .is_ok())
        })
        .await
        .map_err(|_| DomainError::Persistence("password verification task failed".into()))?
    }
}

#[derive(Debug, Clone)]
pub struct JwtTokenService {
    secret: Vec<u8>,
    access_ttl_seconds: u64,
    refresh_ttl_seconds: u64,
}

#[derive(Debug, Serialize, Deserialize)]
struct JwtClaims {
    iss: String,
    sub: String,
    role: String,
    token_use: String,
    iat: u64,
    exp: u64,
    jti: String,
}

impl JwtTokenService {
    pub fn new(
        secret: impl AsRef<[u8]>,
        access_ttl_seconds: u64,
        refresh_ttl_seconds: u64,
    ) -> Result<Self, DomainError> {
        let secret = secret.as_ref();
        if secret.len() < 32 || access_ttl_seconds == 0 || refresh_ttl_seconds <= access_ttl_seconds
        {
            return Err(DomainError::Persistence(
                "JWT secret must be at least 32 bytes and refresh lifetime must exceed access lifetime".into(),
            ));
        }
        Ok(Self {
            secret: secret.to_vec(),
            access_ttl_seconds,
            refresh_ttl_seconds,
        })
    }

    fn now() -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or_default()
    }

    fn make_token(
        &self,
        user_id: &UserId,
        role: UserRole,
        kind: TokenKind,
        now: u64,
        exp: u64,
    ) -> Result<(String, String), DomainError> {
        let id = Uuid::new_v4().to_string();
        let claims = JwtClaims {
            iss: JWT_ISSUER.to_string(),
            sub: user_id.as_str().to_string(),
            role: role.as_str().to_string(),
            token_use: kind.as_str().to_string(),
            iat: now,
            exp,
            jti: id.clone(),
        };
        let token = encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(&self.secret),
        )
        .map_err(|_| DomainError::Persistence("token issuance failed".into()))?;
        Ok((token, id))
    }
}

#[async_trait]
impl TokenService for JwtTokenService {
    async fn issue(&self, user_id: &UserId, role: UserRole) -> Result<IssuedTokens, DomainError> {
        let now = Self::now();
        let access_exp = now.saturating_add(self.access_ttl_seconds);
        let refresh_exp = now.saturating_add(self.refresh_ttl_seconds);
        let (access_token, _) =
            self.make_token(user_id, role, TokenKind::Access, now, access_exp)?;
        let (refresh_token, session_id) =
            self.make_token(user_id, role, TokenKind::Refresh, now, refresh_exp)?;
        let refresh_session = RefreshSession::new(session_id, user_id.clone(), role, refresh_exp)?;
        Ok(IssuedTokens {
            pair: TokenPair {
                access_token,
                refresh_token,
                expires_in_seconds: self.access_ttl_seconds,
            },
            refresh_session,
        })
    }

    async fn verify(
        &self,
        token: &str,
        expected_kind: TokenKind,
    ) -> Result<TokenClaims, DomainError> {
        let mut validation = Validation::new(Algorithm::HS256);
        validation.set_issuer(&[JWT_ISSUER]);
        validation.required_spec_claims = ["exp", "iat", "iss", "sub", "jti"]
            .into_iter()
            .map(str::to_string)
            .collect();
        let claims =
            decode::<JwtClaims>(token, &DecodingKey::from_secret(&self.secret), &validation)
                .map_err(|_| DomainError::InvalidCredentials)?
                .claims;
        let kind = match claims.token_use.as_str() {
            "access" => TokenKind::Access,
            "refresh" => TokenKind::Refresh,
            _ => return Err(DomainError::InvalidCredentials),
        };
        if kind != expected_kind || claims.exp <= claims.iat {
            return Err(DomainError::InvalidCredentials);
        }
        let role = UserRole::parse(&claims.role).ok_or(DomainError::InvalidCredentials)?;
        Ok(TokenClaims {
            subject: UserId::new(claims.sub),
            role,
            kind,
            issued_at: claims.iat,
            expires_at: claims.exp,
            token_id: claims.jti,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn argon2_hashes_and_verifies_passwords() {
        let hasher = Argon2PasswordHasher;
        let hash = hasher.hash("correct horse battery staple").await.unwrap();
        assert_ne!(hash, "correct horse battery staple");
        assert!(hash.starts_with("$argon2id$"));
        assert!(
            hasher
                .verify("correct horse battery staple", &hash)
                .await
                .unwrap()
        );
        assert!(!hasher.verify("incorrect", &hash).await.unwrap());
        assert!(
            !hasher
                .verify("anything", "not-a-password-hash")
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn jwt_claims_include_role_subject_and_separate_token_purpose() {
        let tokens =
            JwtTokenService::new("unit-test-secret-at-least-32-bytes-long", 900, 86_400).unwrap();
        let issued = tokens
            .issue(&UserId::new("user-1"), UserRole::Admin)
            .await
            .unwrap();
        let access = tokens
            .verify(&issued.pair.access_token, TokenKind::Access)
            .await
            .unwrap();
        assert_eq!(access.subject.as_str(), "user-1");
        assert_eq!(access.role, UserRole::Admin);
        assert_eq!(access.kind, TokenKind::Access);
        assert!(
            tokens
                .verify(&issued.pair.refresh_token, TokenKind::Access)
                .await
                .is_err()
        );
        let refresh = tokens
            .verify(&issued.pair.refresh_token, TokenKind::Refresh)
            .await
            .unwrap();
        assert_eq!(refresh.token_id, issued.refresh_session.id());
        assert_eq!(refresh.expires_at, issued.refresh_session.expires_at());
    }
}
