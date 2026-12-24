use crate::domain::billing::plan::PlanId;
use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct SubscriptionId(String);

impl SubscriptionId {
    pub fn new(raw: impl Into<String>) -> Self {
        Self(raw.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscriptionStatus {
    Active,
    Exhausted,
    Expired,
    Cancelled,
}

impl SubscriptionStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Active => "active",
            Self::Exhausted => "exhausted",
            Self::Expired => "expired",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(raw: &str) -> Result<Self, DomainError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "active" => Ok(Self::Active),
            "exhausted" => Ok(Self::Exhausted),
            "expired" => Ok(Self::Expired),
            "cancelled" => Ok(Self::Cancelled),
            _ => Err(DomainError::InvalidSubscription),
        }
    }
}

/// Aggregate root for a customer's purchased data/time bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    id: SubscriptionId,
    user_id: String,
    plan_id: PlanId,
    data_limit_bytes: u64,
    used_bytes: u64,
    started_at: u64,
    expires_at: u64,
    payment_reference: String,
    status: SubscriptionStatus,
}

impl Subscription {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        id: SubscriptionId,
        user_id: impl Into<String>,
        plan_id: PlanId,
        data_limit_bytes: u64,
        started_at: u64,
        expires_at: u64,
        payment_reference: impl Into<String>,
    ) -> Result<Self, DomainError> {
        let user_id = user_id.into();
        let payment_reference = payment_reference.into();
        if user_id.trim().is_empty()
            || data_limit_bytes == 0
            || expires_at <= started_at
            || payment_reference.trim().is_empty()
        {
            return Err(DomainError::InvalidSubscription);
        }
        Ok(Self {
            id,
            user_id: user_id.trim().to_string(),
            plan_id,
            data_limit_bytes,
            used_bytes: 0,
            started_at,
            expires_at,
            payment_reference: payment_reference.trim().to_string(),
            status: SubscriptionStatus::Active,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rehydrate(
        id: SubscriptionId,
        user_id: String,
        plan_id: PlanId,
        data_limit_bytes: u64,
        used_bytes: u64,
        started_at: u64,
        expires_at: u64,
        payment_reference: String,
        status: SubscriptionStatus,
    ) -> Result<Self, DomainError> {
        let mut sub = Self::new(
            id,
            user_id,
            plan_id,
            data_limit_bytes,
            started_at,
            expires_at,
            payment_reference,
        )?;
        sub.used_bytes = used_bytes.min(data_limit_bytes);
        sub.status = status;
        Ok(sub)
    }

    pub fn id(&self) -> &SubscriptionId {
        &self.id
    }

    pub fn user_id(&self) -> &str {
        &self.user_id
    }

    pub fn plan_id(&self) -> &PlanId {
        &self.plan_id
    }

    pub fn data_limit_bytes(&self) -> u64 {
        self.data_limit_bytes
    }

    pub fn used_bytes(&self) -> u64 {
        self.used_bytes
    }

    pub fn remaining_bytes(&self) -> u64 {
        self.data_limit_bytes.saturating_sub(self.used_bytes)
    }

    pub fn started_at(&self) -> u64 {
        self.started_at
    }

    pub fn expires_at(&self) -> u64 {
        self.expires_at
    }

    pub fn payment_reference(&self) -> &str {
        &self.payment_reference
    }

    pub fn status(&self) -> SubscriptionStatus {
        self.status
    }

    pub fn ensure_usable(&self, now: u64) -> Result<(), DomainError> {
        if self.status == SubscriptionStatus::Cancelled {
            return Err(DomainError::InvalidSubscription);
        }
        if now >= self.expires_at || self.status == SubscriptionStatus::Expired {
            return Err(DomainError::SubscriptionExpired(
                self.id.as_str().to_string(),
            ));
        }
        if self.remaining_bytes() == 0 || self.status == SubscriptionStatus::Exhausted {
            return Err(DomainError::SubscriptionExhausted(
                self.id.as_str().to_string(),
            ));
        }
        Ok(())
    }

    pub fn is_usable_at(&self, now: u64) -> bool {
        self.ensure_usable(now).is_ok()
    }

    pub fn consume_bytes(&mut self, bytes: u64, now: u64) -> Result<(), DomainError> {
        self.ensure_usable(now)?;
        self.used_bytes = self
            .used_bytes
            .saturating_add(bytes)
            .min(self.data_limit_bytes);
        if self.used_bytes >= self.data_limit_bytes {
            self.status = SubscriptionStatus::Exhausted;
        }
        Ok(())
    }

    pub fn mark_expired(&mut self) {
        if self.status == SubscriptionStatus::Active {
            self.status = SubscriptionStatus::Expired;
        }
    }
}
