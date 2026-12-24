use std::sync::Arc;

use crate::application::ports::{
    CredentialRepository, PlanRepository, SubscriptionRepository, UserRepository,
};
use crate::domain::error::DomainError;
use crate::domain::user::{User, UserRole};

pub struct ListedUser {
    pub user: User,
    pub role: UserRole,
    pub active_plan: Option<String>,
    pub has_active_subscription: bool,
}

/// Read path kept separate from the write path (CQRS-lite).
pub struct ListUsers {
    users: Arc<dyn UserRepository>,
    credentials: Arc<dyn CredentialRepository>,
    subscriptions: Arc<dyn SubscriptionRepository>,
    plans: Arc<dyn PlanRepository>,
}

impl ListUsers {
    pub fn new(
        users: Arc<dyn UserRepository>,
        credentials: Arc<dyn CredentialRepository>,
        subscriptions: Arc<dyn SubscriptionRepository>,
        plans: Arc<dyn PlanRepository>,
    ) -> Self {
        Self {
            users,
            credentials,
            subscriptions,
            plans,
        }
    }

    pub async fn execute(&self) -> Result<Vec<ListedUser>, DomainError> {
        let users = self.users.all().await?;
        let mut out = Vec::with_capacity(users.len());
        for user in users {
            let role = self
                .credentials
                .find_by_user_id(user.id())
                .await?
                .map(|c| c.role())
                .unwrap_or(UserRole::Customer);
            let sub = self
                .subscriptions
                .find_active_by_user(user.id().as_str())
                .await?;
            let (has_active_subscription, active_plan) = match sub {
                Some(s) => {
                    let plan_name = self
                        .plans
                        .find_by_id(s.plan_id())
                        .await?
                        .map(|p| p.name().to_string());
                    (true, plan_name)
                }
                None => (false, None),
            };
            out.push(ListedUser {
                user,
                role,
                active_plan,
                has_active_subscription,
            });
        }
        Ok(out)
    }
}
