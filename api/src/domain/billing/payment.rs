use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PaymentId(String);

impl PaymentId {
    pub fn new(raw: impl Into<String>) -> Self {
        Self(raw.into())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PaymentStatus {
    Recorded,
}

impl PaymentStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            PaymentStatus::Recorded => "recorded",
        }
    }
}

/// Aggregate root for a customer payment. Idempotent by external `reference`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Payment {
    id: PaymentId,
    user_id: String,
    amount_cents: u64,
    currency: String,
    reference: String,
    status: PaymentStatus,
    recorded_at: u64,
}

impl Payment {
    pub fn new(
        id: PaymentId,
        user_id: impl Into<String>,
        amount_cents: u64,
        currency: impl AsRef<str>,
        reference: impl AsRef<str>,
        recorded_at: u64,
    ) -> Result<Self, DomainError> {
        let user_id = user_id.into();
        if user_id.trim().is_empty() {
            return Err(DomainError::InvalidPayment(
                "user_id must not be empty".to_string(),
            ));
        }
        if amount_cents == 0 {
            return Err(DomainError::InvalidPayment(
                "amount_cents must be greater than zero".to_string(),
            ));
        }
        let currency = currency.as_ref().trim().to_uppercase();
        if currency.len() != 3 || !currency.chars().all(|c| c.is_ascii_alphabetic()) {
            return Err(DomainError::InvalidPayment(format!(
                "invalid currency code: {}",
                currency
            )));
        }
        let reference = reference.as_ref().trim().to_string();
        if reference.is_empty() || reference.len() > 128 {
            return Err(DomainError::InvalidPayment(
                "reference must be between 1 and 128 characters".to_string(),
            ));
        }
        Ok(Self {
            id,
            user_id: user_id.trim().to_string(),
            amount_cents,
            currency,
            reference,
            status: PaymentStatus::Recorded,
            recorded_at,
        })
    }

    pub fn id(&self) -> &PaymentId {
        &self.id
    }

    pub fn user_id(&self) -> &str {
        &self.user_id
    }

    pub fn amount_cents(&self) -> u64 {
        self.amount_cents
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    pub fn reference(&self) -> &str {
        &self.reference
    }

    pub fn status(&self) -> PaymentStatus {
        self.status
    }

    pub fn recorded_at(&self) -> u64 {
        self.recorded_at
    }
}
