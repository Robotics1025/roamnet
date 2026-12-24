use std::sync::Arc;

use crate::application::ports::PlanRepository;
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::error::DomainError;

#[derive(Debug, Clone)]
pub struct UpdatePlanCommand {
    pub plan_id: String,
    pub name: String,
    pub price_cents: u64,
    pub currency: String,
    pub data_limit_bytes: u64,
    pub duration_seconds: u64,
    pub speed_limit_kbps: u32,
    pub active: bool,
}

pub struct UpdatePlan {
    plans: Arc<dyn PlanRepository>,
}

impl UpdatePlan {
    pub fn new(plans: Arc<dyn PlanRepository>) -> Self {
        Self { plans }
    }

    pub async fn execute(&self, cmd: UpdatePlanCommand) -> Result<Plan, DomainError> {
        let id = PlanId::new(cmd.plan_id);
        let existing = self
            .plans
            .find_by_id(&id)
            .await?
            .ok_or_else(|| DomainError::PlanNotFound(id.as_str().to_string()))?;
        let mut updated = Plan::new(
            existing.id().clone(),
            cmd.name,
            cmd.price_cents,
            cmd.currency,
            cmd.data_limit_bytes,
            cmd.duration_seconds,
            cmd.speed_limit_kbps,
        )?;
        if !cmd.active {
            updated.deactivate();
        }
        self.plans.save(&updated).await?;
        Ok(updated)
    }
}

pub struct DeletePlan {
    plans: Arc<dyn PlanRepository>,
}

impl DeletePlan {
    pub fn new(plans: Arc<dyn PlanRepository>) -> Self {
        Self { plans }
    }

    pub async fn execute(&self, plan_id: &str) -> Result<(), DomainError> {
        let id = PlanId::new(plan_id);
        let removed = self.plans.delete(&id).await?;
        if !removed {
            return Err(DomainError::PlanNotFound(id.as_str().to_string()));
        }
        Ok(())
    }
}
