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

/// Aggregate root for a sellable plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Plan {
    id: PlanId,
    name: String,
    price_cents: u64,
    active: bool,
}

impl Plan {
    pub fn new(id: PlanId, name: String, price_cents: u64) -> Result<Self, DomainError> {
        if name.trim().is_empty() || name.len() > 120 {
            return Err(DomainError::InvalidPlan);
        }
        Ok(Self {
            id,
            name: name.trim().to_string(),
            price_cents,
            active: true,
        })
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

    pub fn is_active(&self) -> bool {
        self.active
    }

    pub fn deactivate(&mut self) {
        self.active = false;
    }
}
