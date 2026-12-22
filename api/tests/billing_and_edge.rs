//! Billing (Payment, ListPlans, ListVouchers) and Edge (Heartbeat, ListRouters) tests.

use std::sync::Arc;

use roamnet_api::application::ports::{Clock, VoucherRepository};
use roamnet_api::application::use_cases::list_plans::ListPlans;
use roamnet_api::application::use_cases::list_vouchers::ListVouchers;
use roamnet_api::application::use_cases::record_heartbeat::{
    ListRouters, RecordHeartbeat, RecordHeartbeatCommand,
};
use roamnet_api::application::use_cases::record_payment::{RecordPayment, RecordPaymentCommand};
use roamnet_api::domain::billing::payment::{Payment, PaymentId};
use roamnet_api::domain::billing::plan::{Plan, PlanId};
use roamnet_api::domain::billing::voucher::{Voucher, VoucherCode};
use roamnet_api::domain::edge::RouterStatus;
use roamnet_api::domain::error::DomainError;
use roamnet_api::infrastructure::adapters::in_memory::{
    InMemoryPaymentRepository, InMemoryPlanRepository, InMemoryRouterHeartbeatRepository,
    InMemoryVoucherRepository, RecordingEventPublisher, SequentialPaymentIdGenerator,
};

struct FixedClock(u64);
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

#[test]
fn payment_enforces_invariants() {
    assert!(Payment::new(PaymentId::new("p1"), "usr-1", 0, "USD", "ref-1", 10).is_err());
    assert!(Payment::new(PaymentId::new("p1"), "", 100, "USD", "ref-1", 10).is_err());
    assert!(Payment::new(PaymentId::new("p1"), "usr-1", 100, "US", "ref-1", 10).is_err());
    assert!(Payment::new(PaymentId::new("p1"), "usr-1", 100, "usd", "  ref-1  ", 10)
        .map(|p| p.currency() == "USD" && p.reference() == "ref-1")
        .unwrap());
}

#[tokio::test]
async fn record_payment_is_idempotent_by_reference() {
    let repo = Arc::new(InMemoryPaymentRepository::default());
    let events = Arc::new(RecordingEventPublisher::default());
    let uc = RecordPayment::new(
        repo.clone(),
        Arc::new(SequentialPaymentIdGenerator::default()),
        Arc::new(FixedClock(1_700_000_000)),
        events.clone(),
    );

    let cmd = RecordPaymentCommand {
        user_id: "usr-1".into(),
        amount_cents: 1800,
        currency: "usd".into(),
        reference: "tx-abc-123".into(),
    };
    let first = uc.execute(cmd.clone()).await.unwrap();
    let second = uc.execute(cmd).await.unwrap();
    assert_eq!(first, second);
    assert_eq!(events.snapshot().len(), 1);
}

#[tokio::test]
async fn list_plans_and_list_vouchers_return_stored_items() {
    let plan = Plan::new(PlanId::new("plan-day"), "Day Pass".into(), 400).unwrap();
    let plans = Arc::new(InMemoryPlanRepository::default().with_plan(plan));
    let listed_plans = ListPlans::new(plans).execute().await.unwrap();
    assert_eq!(listed_plans.len(), 1);
    assert_eq!(listed_plans[0].name(), "Day Pass");

    let vouchers = Arc::new(InMemoryVoucherRepository::default());
    let voucher = Voucher::new(VoucherCode::new("ROAM-1234").unwrap(), PlanId::new("plan-day"), None).unwrap();
    vouchers.save(&voucher).await.unwrap();
    let listed_vouchers = ListVouchers::new(vouchers).execute().await.unwrap();
    assert_eq!(listed_vouchers.len(), 1);
    assert_eq!(listed_vouchers[0].code().as_str(), "ROAM-1234");
}

#[tokio::test]
async fn heartbeat_upserts_router_status_and_rejects_invalid_values() {
    let repo = Arc::new(InMemoryRouterHeartbeatRepository::default());
    let events = Arc::new(RecordingEventPublisher::default());
    let record = RecordHeartbeat::new(repo.clone(), Arc::new(FixedClock(100)), events.clone());
    let list = ListRouters::new(repo);

    record
        .execute(RecordHeartbeatCommand {
            router_id: "roamnet-chr".into(),
            status: "online".into(),
        })
        .await
        .unwrap();
    record
        .execute(RecordHeartbeatCommand {
            router_id: "roamnet-chr".into(),
            status: "warning".into(),
        })
        .await
        .unwrap();

    let routers = list.execute().await.unwrap();
    assert_eq!(routers.len(), 1);
    assert_eq!(routers[0].status(), RouterStatus::Warning);
    assert_eq!(events.snapshot().len(), 2);

    let err = record
        .execute(RecordHeartbeatCommand {
            router_id: "roamnet-chr".into(),
            status: "unknown".into(),
        })
        .await
        .unwrap_err();
    assert!(matches!(err, DomainError::InvalidRouterHeartbeat(_)));
}
