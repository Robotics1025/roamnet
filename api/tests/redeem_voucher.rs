//! TDD: these tests were written before the billing domain and use case.

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use roamnet_api::application::ports::{
    Clock, EventPublisher, PlanRepository, SubscriptionIdGenerator, SubscriptionRepository,
    VoucherRepository,
};
use roamnet_api::application::use_cases::redeem_voucher::{RedeemVoucher, RedeemVoucherCommand};
use roamnet_api::domain::billing::plan::{Plan, PlanId};
use roamnet_api::domain::billing::subscription::{Subscription, SubscriptionId};
use roamnet_api::domain::billing::voucher::{Voucher, VoucherCode};
use roamnet_api::domain::error::DomainError;
use roamnet_api::domain::events::DomainEvent;

struct FakeClock {
    now: u64,
}
impl Clock for FakeClock {
    fn now(&self) -> u64 {
        self.now
    }
}

struct FixedSubscriptionIds {
    next: AtomicU64,
}
impl SubscriptionIdGenerator for FixedSubscriptionIds {
    fn generate(&self) -> SubscriptionId {
        SubscriptionId::new(format!("sub-{}", self.next.fetch_add(1, Ordering::Relaxed)))
    }
}

#[derive(Default)]
struct RecordingEvents {
    events: Mutex<Vec<DomainEvent>>,
}
impl EventPublisher for RecordingEvents {
    fn publish(&self, event: DomainEvent) {
        self.events.lock().unwrap().push(event);
    }
}

#[derive(Default)]
struct FakeVouchers {
    voucher: Mutex<Option<Voucher>>,
}
impl FakeVouchers {
    fn with(voucher: Voucher) -> Self {
        Self {
            voucher: Mutex::new(Some(voucher)),
        }
    }
}
#[async_trait]
impl VoucherRepository for FakeVouchers {
    async fn find_by_code(&self, code: &VoucherCode) -> Result<Option<Voucher>, DomainError> {
        Ok(self
            .voucher
            .lock()
            .unwrap()
            .clone()
            .filter(|v| v.code() == code))
    }
    async fn save(&self, voucher: &Voucher) -> Result<(), DomainError> {
        *self.voucher.lock().unwrap() = Some(voucher.clone());
        Ok(())
    }
    async fn all(&self) -> Result<Vec<Voucher>, DomainError> {
        Ok(self.voucher.lock().unwrap().clone().into_iter().collect())
    }
}

struct FakePlans {
    plan: Plan,
}
#[async_trait]
impl PlanRepository for FakePlans {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError> {
        Ok((self.plan.id() == id).then(|| self.plan.clone()))
    }
    async fn all(&self) -> Result<Vec<Plan>, DomainError> {
        Ok(vec![self.plan.clone()])
    }
}

#[derive(Default)]
struct FakeSubscriptions {
    rows: Mutex<Vec<Subscription>>,
}
#[async_trait]
impl SubscriptionRepository for FakeSubscriptions {
    async fn find_by_user_and_plan(
        &self,
        user_id: &str,
        plan_id: &PlanId,
    ) -> Result<Option<Subscription>, DomainError> {
        Ok(self
            .rows
            .lock()
            .unwrap()
            .iter()
            .find(|s| s.user_id() == user_id && s.plan_id() == plan_id)
            .cloned())
    }
    async fn insert(&self, subscription: &Subscription) -> Result<(), DomainError> {
        self.rows.lock().unwrap().push(subscription.clone());
        Ok(())
    }
}

fn fixture(
    now: u64,
    voucher: Voucher,
) -> (
    RedeemVoucher,
    Arc<FakeVouchers>,
    Arc<FakeSubscriptions>,
    Arc<RecordingEvents>,
) {
    let vouchers = Arc::new(FakeVouchers::with(voucher));
    let plans = Arc::new(FakePlans {
        plan: Plan::new(PlanId::new("plan-1"), "Starter".to_string(), 1000).unwrap(),
    });
    let subscriptions = Arc::new(FakeSubscriptions::default());
    let ids = Arc::new(FixedSubscriptionIds {
        next: AtomicU64::new(1),
    });
    let events = Arc::new(RecordingEvents::default());
    let uc = RedeemVoucher::new(
        vouchers.clone(),
        plans,
        subscriptions.clone(),
        ids,
        Arc::new(FakeClock { now }),
        events.clone(),
    );
    (uc, vouchers, subscriptions, events)
}

fn voucher(expires_at: Option<u64>) -> Voucher {
    Voucher::new(
        VoucherCode::new("roam-2026").unwrap(),
        PlanId::new("plan-1"),
        expires_at,
    )
    .unwrap()
}

#[tokio::test]
async fn redeeming_valid_voucher_creates_subscription_and_event() {
    let (uc, vouchers, subscriptions, events) = fixture(1000, voucher(Some(2000)));
    let id = uc
        .execute(RedeemVoucherCommand {
            user_id: "usr-1".into(),
            code: "roam-2026".into(),
        })
        .await
        .unwrap();
    assert_eq!(id.as_str(), "sub-1");
    assert_eq!(subscriptions.rows.lock().unwrap().len(), 1);
    assert!(vouchers.voucher.lock().unwrap().as_ref().unwrap().is_redeemed());
    assert_eq!(events.events.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn redeeming_same_voucher_twice_is_idempotent_for_same_user() {
    let (uc, _, subscriptions, events) = fixture(1000, voucher(Some(2000)));
    let cmd = RedeemVoucherCommand {
        user_id: "usr-1".into(),
        code: "roam-2026".into(),
    };
    let first = uc.execute(cmd.clone()).await.unwrap();
    let second = uc.execute(cmd).await.unwrap();
    assert_eq!(first, second);
    assert_eq!(subscriptions.rows.lock().unwrap().len(), 1);
    assert_eq!(events.events.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn expired_voucher_is_rejected() {
    let (uc, vouchers, subscriptions, _) = fixture(3000, voucher(Some(2000)));
    let result = uc
        .execute(RedeemVoucherCommand {
            user_id: "usr-1".into(),
            code: "roam-2026".into(),
        })
        .await;
    assert!(matches!(result, Err(DomainError::VoucherExpired(_))));
    assert!(subscriptions.rows.lock().unwrap().is_empty());
    assert!(!vouchers.voucher.lock().unwrap().as_ref().unwrap().is_redeemed());
}

#[tokio::test]
async fn invalid_code_is_rejected_without_touching_repositories() {
    let (uc, vouchers, subscriptions, _) = fixture(1000, voucher(Some(2000)));
    let result = uc
        .execute(RedeemVoucherCommand {
            user_id: "usr-1".into(),
            code: "bad".into(),
        })
        .await;
    assert!(matches!(result, Err(DomainError::InvalidVoucherCode(_))));
    assert!(!vouchers.voucher.lock().unwrap().as_ref().unwrap().is_redeemed());
    assert!(subscriptions.rows.lock().unwrap().is_empty());
}
