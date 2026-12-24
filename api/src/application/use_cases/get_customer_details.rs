use std::sync::Arc;

use crate::application::ports::{
    CredentialRepository, PaymentRepository, PlanRepository, SubscriptionRepository, UserRepository,
};
use crate::domain::billing::payment::Payment;
use crate::domain::billing::plan::Plan;
use crate::domain::billing::subscription::Subscription;
use crate::domain::error::DomainError;
use crate::domain::user::{User, UserId, UserRole};

pub struct CustomerDetails {
    pub user: User,
    pub role: UserRole,
    pub active_subscription: Option<(Subscription, Option<Plan>)>,
    pub payments: Vec<Payment>,
}

pub struct GetCustomerDetails {
    users: Arc<dyn UserRepository>,
    credentials: Arc<dyn CredentialRepository>,
    subscriptions: Arc<dyn SubscriptionRepository>,
    plans: Arc<dyn PlanRepository>,
    payments: Arc<dyn PaymentRepository>,
}

impl GetCustomerDetails {
    pub fn new(
        users: Arc<dyn UserRepository>,
        credentials: Arc<dyn CredentialRepository>,
        subscriptions: Arc<dyn SubscriptionRepository>,
        plans: Arc<dyn PlanRepository>,
        payments: Arc<dyn PaymentRepository>,
    ) -> Self {
        Self {
            users,
            credentials,
            subscriptions,
            plans,
            payments,
        }
    }

    pub async fn execute(&self, user_id: &str) -> Result<CustomerDetails, DomainError> {
        let id = UserId::new(user_id);
        let user = self
            .users
            .find_by_id(&id)
            .await?
            .ok_or_else(|| DomainError::UserNotFound(id.as_str().to_string()))?;
        let role = self
            .credentials
            .find_by_user_id(&id)
            .await?
            .map(|c| c.role())
            .unwrap_or(UserRole::Customer);
        let active_subscription = match self.subscriptions.find_active_by_user(id.as_str()).await? {
            Some(sub) => {
                let plan = self.plans.find_by_id(sub.plan_id()).await?;
                Some((sub, plan))
            }
            None => None,
        };
        let payments = self
            .payments
            .all()
            .await?
            .into_iter()
            .filter(|p| p.user_id() == id.as_str())
            .collect();
        Ok(CustomerDetails {
            user,
            role,
            active_subscription,
            payments,
        })
    }
}
