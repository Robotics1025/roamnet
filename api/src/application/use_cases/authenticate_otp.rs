//! Phone OTP authentication. Verifies a server-issued one-time code, creates
//! the customer on first sign-in with a random credential, and issues JWTs.

use std::sync::Arc;

use rand::RngCore;

use crate::application::ports::{
    CredentialRepository, EventPublisher, IdGenerator, OtpService, PasswordHasher,
};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, PasswordCredential, User, UserRole};

#[derive(Debug, Clone)]
pub struct AuthenticateOtpCommand {
    pub phone: String,
    pub code: String,
    pub otp_token: String,
    pub display_name: Option<String>,
}

/// Normalizes a phone number into the stable backend identity (email).
pub fn phone_to_email(phone: &str) -> Result<String, DomainError> {
    let digits: String = phone.chars().filter(|c| c.is_ascii_digit()).collect();
    let local = digits.strip_prefix("256").unwrap_or(&digits);
    if local.len() != 9 || !local.starts_with('7') {
        return Err(DomainError::Unauthorized(
            "phone must be a 9-digit Ugandan mobile number".into(),
        ));
    }
    Ok(format!("{local}@phone.roamnet.local"))
}

pub struct AuthenticateOtp {
    users: Arc<dyn crate::application::ports::UserRepository>,
    credentials: Arc<dyn CredentialRepository>,
    password_hasher: Arc<dyn PasswordHasher>,
    tokens: Arc<dyn crate::application::ports::TokenService>,
    sessions: Arc<dyn crate::application::ports::RefreshSessionRepository>,
    otp: Arc<dyn OtpService>,
    ids: Arc<dyn IdGenerator>,
    events: Arc<dyn EventPublisher>,
}

impl AuthenticateOtp {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        users: Arc<dyn crate::application::ports::UserRepository>,
        credentials: Arc<dyn CredentialRepository>,
        password_hasher: Arc<dyn PasswordHasher>,
        tokens: Arc<dyn crate::application::ports::TokenService>,
        sessions: Arc<dyn crate::application::ports::RefreshSessionRepository>,
        otp: Arc<dyn OtpService>,
        ids: Arc<dyn IdGenerator>,
        events: Arc<dyn EventPublisher>,
    ) -> Self {
        Self {
            users,
            credentials,
            password_hasher,
            tokens,
            sessions,
            otp,
            ids,
            events,
        }
    }

    pub async fn execute(
        &self,
        cmd: AuthenticateOtpCommand,
    ) -> Result<crate::application::ports::TokenPair, DomainError> {
        let phone = cmd.phone.trim().to_owned();
        let email = Email::new(&phone_to_email(&phone)?)?;
        self.otp
            .verify(&phone, cmd.code.trim(), cmd.otp_token.trim())
            .await?;

        let user_id = match self.users.find_by_email(&email).await? {
            Some(user) => user.id().clone(),
            None => {
                let id = self.ids.generate();
                let name = cmd
                    .display_name
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .unwrap_or("RoamNet Customer");
                let user = User::new(id.clone(), email.clone(), name.to_string())?;
                let mut random = [0_u8; 32];
                rand::rngs::OsRng.fill_bytes(&mut random);
                let password = hex(&random);
                let hash = self.password_hasher.hash(&password).await?;
                let credential = PasswordCredential::new(id.clone(), hash, UserRole::Customer)?;
                self.users.insert(&user).await?;
                if let Err(error) = self.credentials.insert(&credential).await {
                    return Err(DomainError::Persistence(format!(
                        "credential registration failed: {error}"
                    )));
                }
                self.events.publish(DomainEvent::UserRegistered {
                    user_id: id.as_str().to_string(),
                    email: email.as_str().to_string(),
                });
                id
            }
        };

        let issued = self
            .tokens
            .issue(&user_id, crate::domain::user::UserRole::Customer)
            .await?;
        self.sessions.insert(&issued.refresh_session).await?;
        Ok(issued.pair)
    }
}

fn hex(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}
