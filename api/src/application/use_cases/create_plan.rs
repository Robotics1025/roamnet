//! CreatePlan — admin writes a sellable data/time bundle.

use std::sync::Arc;

use crate::application::ports::{EventPublisher, PlanRepository};
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;

#[derive(Debug, Clone)]
pub struct CreatePlanCommand {
    pub name: String,
    pub price_cents: u64,
    pub currency: String,
    pub data_limit_bytes: u64,
    pub duration_seconds: u64,
    pub speed_limit_kbps: u32,
}

pub struct CreatePlan {
    plans: Arc<dyn PlanRepository>,
    events: Arc<dyn EventPublisher>,
}

impl CreatePlan {
    pub fn new(plans: Arc<dyn PlanRepository>, events: Arc<dyn EventPublisher>) -> Self {
        Self { plans, events }
    }

    pub async fn execute(&self, cmd: CreatePlanCommand) -> Result<Plan, DomainError> {
        let id = PlanId::new(format!("plan-{}", uuid::Uuid::new_v4().simple()));
        let plan = Plan::new(
            id,
            cmd.name,
            cmd.price_cents,
            cmd.currency,
            cmd.data_limit_bytes,
            cmd.duration_seconds,
            cmd.speed_limit_kbps,
        )?;
        self.plans.insert(&plan).await?;
        self.events.publish(DomainEvent::PlanCreated {
            plan_id: plan.id().as_str().to_string(),
            name: plan.name().to_string(),
        });
        Ok(plan)
    }
}
