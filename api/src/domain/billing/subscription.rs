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

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Subscription {
    id: SubscriptionId,
    user_id: String,
    plan_id: PlanId,
    voucher_code: Option<String>,
}

impl Subscription {
    pub fn new(
        id: SubscriptionId,
        user_id: impl Into<String>,
        plan_id: PlanId,
        voucher_code: Option<String>,
    ) -> Result<Self, DomainError> {
        let user_id = user_id.into();
        if user_id.trim().is_empty() {
            return Err(DomainError::InvalidSubscription);
        }
        Ok(Self {
            id,
            user_id,
            plan_id,
            voucher_code,
        })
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

    pub fn voucher_code(&self) -> Option<&str> {
        self.voucher_code.as_deref()
    }
}
