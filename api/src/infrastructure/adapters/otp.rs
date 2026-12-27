//! Server-signed, short-lived phone OTPs. In sandbox mode the code is returned
//! by the API (no SMS provider); production deployments must send it over SMS
//! and use a shared replay store rather than the single-process consumed set.

use std::collections::HashSet;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;

use crate::application::ports::{IssuedOtp, OtpService};
use crate::application::use_cases::authenticate_otp::phone_to_email;
use crate::domain::error::DomainError;

type HmacSha256 = Hmac<Sha256>;
const OTP_TTL_SECS: u64 = 300;

pub struct SandboxOtpService {
    key: Vec<u8>,
    consumed: Mutex<HashSet<String>>,
}

impl SandboxOtpService {
    pub fn new(secret: &str) -> Result<Self, String> {
        let key = hex_decode(secret)
            .ok_or_else(|| "ROAMNET_OTP_SECRET must be hex-encoded".to_string())?;
        if key.len() < 32 {
            return Err("ROAMNET_OTP_SECRET must decode to at least 32 bytes".into());
        }
        Ok(Self {
            key,
            consumed: Mutex::new(HashSet::new()),
        })
    }

    fn sign(&self, phone: &str, code: &str, expires_at: u64) -> String {
        let mut mac = HmacSha256::new_from_slice(&self.key).expect("HMAC key length validated");
        mac.update(format!("{phone}\n{code}\n{expires_at}").as_bytes());
        hex_encode(&mac.finalize().into_bytes())
    }
}

#[async_trait::async_trait]
impl OtpService for SandboxOtpService {
    async fn request(&self, phone: &str) -> Result<IssuedOtp, DomainError> {
        let _ = phone_to_email(phone)?;
        let phone = phone.trim().to_owned();
        let mut bytes = [0_u8; 4];
        rand::rngs::OsRng.fill_bytes(&mut bytes);
        let code = format!("{:06}", u32::from_be_bytes(bytes) % 1_000_000);
        let expires_at = now_secs() + OTP_TTL_SECS;
        let signature = self.sign(&phone, &code, expires_at);
        Ok(IssuedOtp {
            phone: phone.clone(),
            code: code.clone(),
            expires_at,
            otp_token: format!("{code}|{expires_at}|{signature}"),
        })
    }

    async fn verify(
        &self,
        phone: &str,
        code: &str,
        otp_token: &str,
    ) -> Result<(), DomainError> {
        let phone = phone.trim();
        let parts: Vec<&str> = otp_token.split('|').collect();
        if parts.len() != 3 {
            return Err(DomainError::InvalidCredentials);
        }
        let (token_code, expires_raw, provided) = (parts[0], parts[1], parts[2]);
        let expires_at: u64 = expires_raw
            .parse()
            .map_err(|_| DomainError::InvalidCredentials)?;
        if expires_at < now_secs()
            || token_code != code
            || token_code.len() != 6
            || !token_code.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(DomainError::InvalidCredentials);
        }
        let expected = self.sign(phone, token_code, expires_at);
        if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
            return Err(DomainError::InvalidCredentials);
        }
        let replay_key = format!("{phone}|{otp_token}");
        let mut consumed = self
            .consumed
            .lock()
            .map_err(|_| DomainError::Persistence("OTP replay cache unavailable".into()))?;
        let now = now_secs();
        consumed.retain(|entry| {
            entry
                .rsplit_once('|')
                .and_then(|(_, token)| token.split('|').nth(1))
                .and_then(|exp| exp.parse::<u64>().ok())
                .is_some_and(|exp| exp >= now)
        });
        if !consumed.insert(replay_key) {
            return Err(DomainError::InvalidCredentials);
        }
        Ok(())
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().zip(b.iter()).fold(0_u8, |acc, (x, y)| acc | (x ^ y)) == 0
}

fn hex_encode(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        out.push(HEX[(byte >> 4) as usize] as char);
        out.push(HEX[(byte & 0x0f) as usize] as char);
    }
    out
}

fn hex_decode(value: &str) -> Option<Vec<u8>> {
    if value.len() % 2 != 0 || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..value.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&value[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn issues_signed_otps_and_rejects_replay_or_tampering() {
        let service = SandboxOtpService::new(&"ef".repeat(32)).unwrap();
        let issued = service.request("+256700123456").await.unwrap();
        assert_eq!(issued.code.len(), 6);
        assert!(service
            .verify("+256700123456", &issued.code, &issued.otp_token)
            .await
            .is_ok());
        assert!(service
            .verify("+256700123456", &issued.code, &issued.otp_token)
            .await
            .is_err());
        assert!(service.verify("700123456", "000000", &issued.otp_token).await.is_err());
        assert!(service.request("12345").await.is_err());
    }
}
