use std::sync::Arc;

use crate::application::ports::PlanRepository;
use crate::domain::billing::plan::Plan;
use crate::domain::error::DomainError;

/// Read path for sellable plans (CQRS-lite).
pub struct ListPlans {
    plans: Arc<dyn PlanRepository>,
}

impl ListPlans {
    pub fn new(plans: Arc<dyn PlanRepository>) -> Self {
        Self { plans }
    }

    pub async fn execute(&self) -> Result<Vec<Plan>, DomainError> {
        self.plans.all().await
    }
}
