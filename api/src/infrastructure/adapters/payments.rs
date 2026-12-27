//! Lab sandbox Mobile Money verifier. Issues HMAC-signed payment receipts so the
//! API never trusts a client-invented reference. Production deployments should
//! replace this with a provider-backed PaymentVerifier that validates signed
//! MTN MoMo / Airtel Money webhooks.

use hmac::{Hmac, Mac};
use rand::RngCore;
use sha2::Sha256;

use crate::application::ports::PaymentVerifier;
use crate::domain::error::DomainError;

type HmacSha256 = Hmac<Sha256>;

pub struct SandboxPaymentVerifier {
    key: Vec<u8>,
}

impl SandboxPaymentVerifier {
    pub fn new(secret: &str) -> Result<Self, String> {
        let key = hex_decode(secret)
            .ok_or_else(|| "ROAMNET_PAYMENT_VERIFICATION_SECRET must be hex-encoded".to_string())?;
        if key.len() < 32 {
            return Err(
                "ROAMNET_PAYMENT_VERIFICATION_SECRET must decode to at least 32 bytes".into(),
            );
        }
        Ok(Self { key })
    }

    fn sign(&self, reference: &str, amount_cents: u64, currency: &str, phone: &str) -> String {
        let mut mac = HmacSha256::new_from_slice(&self.key).expect("HMAC key length validated");
        mac.update(format!("{reference}\n{amount_cents}\n{currency}\n{phone}").as_bytes());
        hex_encode(&mac.finalize().into_bytes())
    }

    /// Issues a signed sandbox receipt for a simulated MoMo charge.
    pub fn charge(
        &self,
        phone: &str,
        amount_cents: u64,
        currency: &str,
    ) -> Result<(String, String), DomainError> {
        if phone.trim().is_empty() || amount_cents == 0 || currency.trim().is_empty() {
            return Err(DomainError::InvalidPayment(
                "phone, amount and currency are required".into(),
            ));
        }
        let mut suffix = [0_u8; 8];
        rand::rngs::OsRng.fill_bytes(&mut suffix);
        let reference = format!("MOMO-SBX-{}", hex_encode(&suffix));
        let signature = self.sign(&reference, amount_cents, currency, phone.trim());
        Ok((
            reference.clone(),
            format!("{reference}|{}|{signature}", phone.trim()),
        ))
    }
}

#[async_trait::async_trait]
impl PaymentVerifier for SandboxPaymentVerifier {
    async fn verify(
        &self,
        token: &str,
        amount_cents: u64,
        currency: &str,
    ) -> Result<String, DomainError> {
        let parts: Vec<&str> = token.split('|').collect();
        if parts.len() != 3 {
            return Err(DomainError::InvalidPayment(
                "malformed payment token".into(),
            ));
        }
        let (reference, phone, provided) = (parts[0], parts[1], parts[2]);
        if reference.is_empty() || !reference.starts_with("MOMO-SBX-") || phone.is_empty() {
            return Err(DomainError::InvalidPayment("invalid payment token".into()));
        }
        let expected = self.sign(reference, amount_cents, currency, phone);
        if !constant_time_eq(provided.as_bytes(), expected.as_bytes()) {
            return Err(DomainError::InvalidPayment(
                "payment signature mismatch".into(),
            ));
        }
        Ok(reference.to_string())
    }
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .zip(b.iter())
        .fold(0_u8, |acc, (x, y)| acc | (x ^ y))
        == 0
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
    async fn charges_verify_only_for_the_exact_amount_currency_and_phone() {
        let verifier = SandboxPaymentVerifier::new(&"ab".repeat(32)).unwrap();
        let (reference, token) = verifier.charge("+256700000000", 100_000, "UGX").unwrap();
        assert!(reference.starts_with("MOMO-SBX-"));
        assert_eq!(verifier.verify(&token, 100_000, "UGX").await, Ok(reference));
        assert!(verifier.verify(&token, 200_000, "UGX").await.is_err());
        assert!(verifier.verify(&token, 100_000, "KES").await.is_err());
        assert!(
            verifier
                .verify("MOMO-SBX-abc|+256700000000|bad", 100_000, "UGX")
                .await
                .is_err()
        );
    }
}
