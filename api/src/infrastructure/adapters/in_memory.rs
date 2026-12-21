//! Swap this adapter for SQLx/PostgreSQL without touching domain or use cases.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::{
    Clock, EventPublisher, IdGenerator, PlanRepository, SubscriptionIdGenerator,
    SubscriptionRepository, UserRepository, VoucherRepository,
};
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::billing::subscription::{Subscription, SubscriptionId};
use crate::domain::billing::voucher::{Voucher, VoucherCode};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, User, UserId};

#[derive(Default)]
pub struct InMemoryUserRepository {
    users: Mutex<Vec<User>>,
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn insert(&self, user: &User) -> Result<(), DomainError> {
        let mut users = self.users.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        if users.iter().any(|u| u.email() == user.email()) {
            return Err(DomainError::UserAlreadyExists(user.email().as_str().to_string()));
        }
        users.push(user.clone());
        Ok(())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError> {
        let users = self.users.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(users.iter().find(|u| u.email() == email).cloned())
    }

    async fn all(&self) -> Result<Vec<User>, DomainError> {
        let users = self.users.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(users.clone())
    }
}

pub struct SequentialIdGenerator {
    next: AtomicU64,
}

impl Default for SequentialIdGenerator {
    fn default() -> Self {
        Self {
            next: AtomicU64::new(1),
        }
    }
}

impl IdGenerator for SequentialIdGenerator {
    fn generate(&self) -> UserId {
        let n = self.next.fetch_add(1, Ordering::Relaxed);
        UserId::new(format!("usr-{n}"))
    }
}

#[derive(Default)]
pub struct RecordingEventPublisher {
    events: Mutex<Vec<DomainEvent>>,
}

impl EventPublisher for RecordingEventPublisher {
    fn publish(&self, event: DomainEvent) {
        if let Ok(mut events) = self.events.lock() {
            events.push(event);
        }
    }
}

impl RecordingEventPublisher {
    pub fn snapshot(&self) -> Vec<DomainEvent> {
        self.events.lock().map(|e| e.clone()).unwrap_or_default()
    }
}

#[derive(Default)]
pub struct InMemoryVoucherRepository {
    vouchers: Mutex<Vec<Voucher>>,
}

#[async_trait]
impl VoucherRepository for InMemoryVoucherRepository {
    async fn find_by_code(&self, code: &VoucherCode) -> Result<Option<Voucher>, DomainError> {
        let vouchers = self.vouchers.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(vouchers.iter().find(|v| v.code() == code).cloned())
    }

    async fn save(&self, voucher: &Voucher) -> Result<(), DomainError> {
        let mut vouchers = self.vouchers.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        if let Some(existing) = vouchers.iter_mut().find(|v| v.code() == voucher.code()) {
            *existing = voucher.clone();
        } else {
            vouchers.push(voucher.clone());
        }
        Ok(())
    }
}

#[derive(Default)]
pub struct InMemoryPlanRepository {
    plans: Mutex<Vec<Plan>>,
}

#[async_trait]
impl PlanRepository for InMemoryPlanRepository {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError> {
        let plans = self.plans.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(plans.iter().find(|p| p.id() == id).cloned())
    }
}

impl InMemoryPlanRepository {
    pub fn with_plan(mut self, plan: Plan) -> Self {
        self.plans = Mutex::new(vec![plan]);
        self
    }
}

#[derive(Default)]
pub struct InMemorySubscriptionRepository {
    subscriptions: Mutex<Vec<Subscription>>,
}

#[async_trait]
impl SubscriptionRepository for InMemorySubscriptionRepository {
    async fn find_by_user_and_plan(
        &self,
        user_id: &str,
        plan_id: &PlanId,
    ) -> Result<Option<Subscription>, DomainError> {
        let subscriptions = self
            .subscriptions
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(subscriptions
            .iter()
            .find(|s| s.user_id() == user_id && s.plan_id() == plan_id)
            .cloned())
    }

    async fn insert(&self, subscription: &Subscription) -> Result<(), DomainError> {
        let mut subscriptions = self
            .subscriptions
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        subscriptions.push(subscription.clone());
        Ok(())
    }
}

pub struct SequentialSubscriptionIdGenerator {
    next: AtomicU64,
}

impl Default for SequentialSubscriptionIdGenerator {
    fn default() -> Self {
        Self {
            next: AtomicU64::new(1),
        }
    }
}

impl SubscriptionIdGenerator for SequentialSubscriptionIdGenerator {
    fn generate(&self) -> SubscriptionId {
        SubscriptionId::new(format!(
            "sub-{}",
            self.next.fetch_add(1, Ordering::Relaxed)
        ))
    }
}

pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or_default()
    }
}
