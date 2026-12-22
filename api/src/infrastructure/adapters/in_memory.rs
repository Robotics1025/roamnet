//! Swap this adapter for SQLx/PostgreSQL without touching domain or use cases.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

use async_trait::async_trait;

use crate::application::ports::{
    Clock, CredentialRepository, EventPublisher, IdGenerator, PaymentIdGenerator, PaymentRepository,
    PlanRepository, RefreshSessionRepository, RouterHeartbeatRepository,
    SessionDisconnecter, SessionQueryPort, SessionRepository, SubscriptionIdGenerator,
    SubscriptionRepository, UserRepository, VoucherRepository,
};
use crate::domain::auth::RefreshSession;
use crate::domain::billing::payment::{Payment, PaymentId};
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::billing::subscription::{Subscription, SubscriptionId};
use crate::domain::billing::voucher::{Voucher, VoucherCode};
use crate::domain::edge::{RouterHeartbeat, RouterId};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::user::{Email, PasswordCredential, User, UserId};
use crate::domain::usage::{AccountingSession, Page, PageRequest, SessionId, SessionStatus};

#[derive(Default)]
pub struct InMemoryUserRepository {
    users: Mutex<Vec<User>>,
}

#[async_trait]
impl UserRepository for InMemoryUserRepository {
    async fn insert(&self, user: &User) -> Result<(), DomainError> {
        let mut users = self
            .users
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if users.iter().any(|u| u.email() == user.email()) {
            return Err(DomainError::UserAlreadyExists(
                user.email().as_str().to_string(),
            ));
        }
        users.push(user.clone());
        Ok(())
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError> {
        let users = self
            .users
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(users.iter().find(|u| u.email() == email).cloned())
    }

    async fn all(&self) -> Result<Vec<User>, DomainError> {
        let users = self
            .users
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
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
        let vouchers = self
            .vouchers
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(vouchers.iter().find(|v| v.code() == code).cloned())
    }

    async fn save(&self, voucher: &Voucher) -> Result<(), DomainError> {
        let mut vouchers = self
            .vouchers
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if let Some(existing) = vouchers.iter_mut().find(|v| v.code() == voucher.code()) {
            *existing = voucher.clone();
        } else {
            vouchers.push(voucher.clone());
        }
        Ok(())
    }

    async fn all(&self) -> Result<Vec<Voucher>, DomainError> {
        let vouchers = self
            .vouchers
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(vouchers.clone())
    }
}

#[derive(Default)]
pub struct InMemoryPlanRepository {
    plans: Mutex<Vec<Plan>>,
}

#[async_trait]
impl PlanRepository for InMemoryPlanRepository {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError> {
        let plans = self
            .plans
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(plans.iter().find(|p| p.id() == id).cloned())
    }

    async fn all(&self) -> Result<Vec<Plan>, DomainError> {
        let plans = self
            .plans
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(plans.clone())
    }
}

impl InMemoryPlanRepository {
    pub fn with_plan(mut self, plan: Plan) -> Self {
        self.plans = Mutex::new(vec![plan]);
        self
    }

    pub fn with_plans(mut self, plans: Vec<Plan>) -> Self {
        self.plans = Mutex::new(plans);
        self
    }
}

#[derive(Default)]
pub struct InMemoryPaymentRepository {
    payments: Mutex<Vec<Payment>>,
}

#[async_trait]
impl PaymentRepository for InMemoryPaymentRepository {
    async fn find_by_reference(&self, reference: &str) -> Result<Option<Payment>, DomainError> {
        let payments = self
            .payments
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(payments
            .iter()
            .find(|p| p.reference() == reference)
            .cloned())
    }

    async fn insert(&self, payment: &Payment) -> Result<(), DomainError> {
        let mut payments = self
            .payments
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if payments.iter().any(|p| p.reference() == payment.reference()) {
            return Err(DomainError::InvalidPayment(format!(
                "duplicate payment reference: {}",
                payment.reference()
            )));
        }
        payments.push(payment.clone());
        Ok(())
    }

    async fn all(&self) -> Result<Vec<Payment>, DomainError> {
        let payments = self
            .payments
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(payments.clone())
    }
}

pub struct SequentialPaymentIdGenerator {
    next: AtomicU64,
}

impl Default for SequentialPaymentIdGenerator {
    fn default() -> Self {
        Self {
            next: AtomicU64::new(1),
        }
    }
}

impl PaymentIdGenerator for SequentialPaymentIdGenerator {
    fn generate(&self) -> PaymentId {
        PaymentId::new(format!(
            "pay-{}",
            self.next.fetch_add(1, Ordering::Relaxed)
        ))
    }
}

#[derive(Default)]
pub struct InMemoryRouterHeartbeatRepository {
    routers: Mutex<Vec<RouterHeartbeat>>,
}

#[async_trait]
impl RouterHeartbeatRepository for InMemoryRouterHeartbeatRepository {
    async fn upsert(&self, heartbeat: &RouterHeartbeat) -> Result<(), DomainError> {
        let mut routers = self
            .routers
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if let Some(existing) = routers
            .iter_mut()
            .find(|r| r.router_id() == heartbeat.router_id())
        {
            *existing = heartbeat.clone();
        } else {
            routers.push(heartbeat.clone());
        }
        Ok(())
    }

    async fn find_by_id(
        &self,
        router_id: &RouterId,
    ) -> Result<Option<RouterHeartbeat>, DomainError> {
        let routers = self
            .routers
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(routers.iter().find(|r| r.router_id() == router_id).cloned())
    }

    async fn all(&self) -> Result<Vec<RouterHeartbeat>, DomainError> {
        let routers = self
            .routers
            .lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(routers.clone())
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

#[derive(Default)]
pub struct InMemoryCredentialRepository {
    credentials: Mutex<Vec<PasswordCredential>>,
}

#[async_trait]
impl CredentialRepository for InMemoryCredentialRepository {
    async fn insert(&self, credential: &PasswordCredential) -> Result<(), DomainError> {
        let mut credentials = self.credentials.lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if credentials.iter().any(|c| c.user_id() == credential.user_id()) {
            return Err(DomainError::Persistence("credential already exists".into()));
        }
        credentials.push(credential.clone());
        Ok(())
    }

    async fn find_by_user_id(&self, user_id: &UserId) -> Result<Option<PasswordCredential>, DomainError> {
        let credentials = self.credentials.lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(credentials.iter().find(|c| c.user_id() == user_id).cloned())
    }
}

#[derive(Default)]
pub struct InMemoryRefreshSessionRepository {
    sessions: Mutex<Vec<RefreshSession>>,
}

#[async_trait]
impl RefreshSessionRepository for InMemoryRefreshSessionRepository {
    async fn insert(&self, session: &RefreshSession) -> Result<(), DomainError> {
        let mut sessions = self.sessions.lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if sessions.iter().any(|s| s.id() == session.id()) {
            return Err(DomainError::Persistence("refresh session already exists".into()));
        }
        sessions.push(session.clone());
        Ok(())
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<RefreshSession>, DomainError> {
        let sessions = self.sessions.lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(sessions.iter().find(|s| s.id() == id).cloned())
    }

    async fn revoke(&self, id: &str) -> Result<bool, DomainError> {
        let mut sessions = self.sessions.lock()
            .map_err(|e| DomainError::Persistence(e.to_string()))?;
        if let Some(session) = sessions.iter_mut().find(|s| s.id() == id && !s.is_revoked()) {
            session.revoke();
            Ok(true)
        } else {
            Ok(false)
        }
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

/// Test/local adapter implementing the radacct read seam and a recording disconnect command.
#[derive(Default)]
pub struct InMemoryRadacctReader {
    sessions: Mutex<Vec<AccountingSession>>,
    disconnected: Mutex<Vec<SessionId>>,
}

impl InMemoryRadacctReader {
    pub fn with_sessions(self, sessions: Vec<AccountingSession>) -> Self {
        if let Ok(mut stored) = self.sessions.lock() { *stored = sessions; }
        self
    }

    pub fn disconnected_ids(&self) -> Vec<SessionId> {
        self.disconnected.lock().map(|ids| ids.clone()).unwrap_or_default()
    }
}

#[async_trait]
impl SessionQueryPort for InMemoryRadacctReader {
    async fn list_sessions(
        &self,
        page: PageRequest,
        status: Option<SessionStatus>,
    ) -> Result<Page<AccountingSession>, DomainError> {
        let sessions = self.sessions.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        let filtered: Vec<_> = sessions.iter()
            .filter(|s| status.is_none_or(|wanted| s.status() == wanted))
            .cloned()
            .collect();
        let total = filtered.len() as u64;
        let start = usize::try_from(page.offset()).unwrap_or(usize::MAX);
        let items = filtered.into_iter().skip(start).take(page.page_size() as usize).collect();
        Ok(Page::new(items, page, total))
    }
}

#[async_trait]
impl SessionRepository for InMemoryRadacctReader {
    async fn find_session(&self, id: &SessionId) -> Result<Option<AccountingSession>, DomainError> {
        let sessions = self.sessions.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        Ok(sessions.iter().find(|session| session.id() == id).cloned())
    }
}

#[async_trait]
impl SessionDisconnecter for InMemoryRadacctReader {
    async fn disconnect(&self, session: &AccountingSession) -> Result<(), DomainError> {
        let mut disconnected = self.disconnected.lock().map_err(|e| DomainError::Persistence(e.to_string()))?;
        disconnected.push(session.id().clone());
        Ok(())
    }
}
