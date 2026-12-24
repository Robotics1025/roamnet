use crate::domain::error::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct PlanId(String);

impl PlanId {
    pub fn new(raw: impl Into<String>) -> Self {
        Self(raw.into())
    }
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Aggregate root for a sellable data/time bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    id: PlanId,
    name: String,
    price_cents: u64,
    currency: String,
    data_limit_bytes: u64,
    duration_seconds: u64,
    speed_limit_kbps: u32,
    active: bool,
}

impl Plan {
    pub fn new(
        id: PlanId,
        name: String,
        price_cents: u64,
        currency: String,
        data_limit_bytes: u64,
        duration_seconds: u64,
        speed_limit_kbps: u32,
    ) -> Result<Self, DomainError> {
        let trimmed = name.trim();
        let currency = currency.trim().to_ascii_uppercase();
        if trimmed.is_empty()
            || trimmed.len() > 120
            || data_limit_bytes == 0
            || duration_seconds == 0
            || speed_limit_kbps == 0
            || currency.len() != 3
            || !currency.bytes().all(|b| b.is_ascii_uppercase())
        {
            return Err(DomainError::InvalidPlan);
        }
        Ok(Self {
            id,
            name: trimmed.to_string(),
            price_cents,
            currency,
            data_limit_bytes,
            duration_seconds,
            speed_limit_kbps,
            active: true,
        })
    }

    #[allow(clippy::too_many_arguments)]
    pub fn rehydrate(
        id: PlanId,
        name: String,
        price_cents: u64,
        currency: String,
        data_limit_bytes: u64,
        duration_seconds: u64,
        speed_limit_kbps: u32,
        active: bool,
    ) -> Result<Self, DomainError> {
        let mut plan = Self::new(
            id,
            name,
            price_cents,
            currency,
            data_limit_bytes,
            duration_seconds,
            speed_limit_kbps,
        )?;
        plan.active = active;
        Ok(plan)
    }

    pub fn id(&self) -> &PlanId {
        &self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn price_cents(&self) -> u64 {
        self.price_cents
    }

    pub fn currency(&self) -> &str {
        &self.currency
    }

    pub fn data_limit_bytes(&self) -> u64 {
        self.data_limit_bytes
    }

    pub fn duration_seconds(&self) -> u64 {
        self.duration_seconds
    }

    pub fn speed_limit_kbps(&self) -> u32 {
        self.speed_limit_kbps
    }

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }
}
