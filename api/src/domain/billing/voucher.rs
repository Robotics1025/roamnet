use crate::domain::billing::plan::PlanId;
use crate::domain::error::DomainError;

/// Value object. Owns formatting and validation rules for voucher codes.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VoucherCode(String);

impl VoucherCode {
    pub fn new(raw: &str) -> Result<Self, DomainError> {
        let code = raw.trim().to_uppercase();
        let valid = code.len() >= 6
            && code.len() <= 32
            && code.chars().all(|c| c.is_ascii_alphanumeric() || c == '-');
        if !valid {
            return Err(DomainError::InvalidVoucherCode(raw.to_string()));
        }
        Ok(Self(code))
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Aggregate root. A voucher can be redeemed exactly once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Voucher {
    code: VoucherCode,
    plan_id: PlanId,
    redeemed_by: Option<String>,
    expires_at: Option<u64>,
}

impl Voucher {
    pub fn new(code: VoucherCode, plan_id: PlanId, expires_at: Option<u64>) -> Result<Self, DomainError> {
        if let Some(expiry) = expires_at {
            if expiry == 0 {
                return Err(DomainError::InvalidVoucherCode(code.as_str().to_string()));
            }
        }
        Ok(Self {
            code,
            plan_id,
            redeemed_by: None,
            expires_at,
        })
    }

    pub fn code(&self) -> &VoucherCode {
        &self.code
    }

    pub fn plan_id(&self) -> &PlanId {
        &self.plan_id
    }

    pub fn expires_at(&self) -> Option<u64> {
        self.expires_at
    }

    pub fn is_redeemed(&self) -> bool {
        self.redeemed_by.is_some()
    }

    pub fn redeemed_by(&self) -> Option<&str> {
        self.redeemed_by.as_deref()
    }

    /// Mutating behaviour lives on the aggregate, not in a use case or SQL string.
    pub fn redeem(&mut self, user_id: &str, now: u64) -> Result<(), DomainError> {
        if user_id.trim().is_empty() {
            return Err(DomainError::InvalidSubscription);
        }
        if self.is_redeemed() {
            return Err(DomainError::VoucherAlreadyRedeemed(
                self.code.as_str().to_string(),
            ));
        }
        if self.expires_at.is_some_and(|expiry| now >= expiry) {
            return Err(DomainError::VoucherExpired(
                self.code.as_str().to_string(),
            ));
        }
        self.redeemed_by = Some(user_id.to_string());
        Ok(())
    }
}
