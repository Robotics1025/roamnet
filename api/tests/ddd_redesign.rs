use roamnet_api::domain::billing::plan::{Plan, PlanId};
use roamnet_api::domain::billing::subscription::{
    Subscription, SubscriptionId, SubscriptionStatus,
};
use roamnet_api::domain::edge::{RouterHealth, RouterId, RouterRecord, RouterTelemetry};
use roamnet_api::domain::error::DomainError;

#[test]
fn plan_enforces_data_duration_speed_and_currency_invariants() {
    let valid = Plan::new(
        PlanId::new("plan-1gb"),
        "1 GB Daily".to_string(),
        5_000,
        "UGX".to_string(),
        1_073_741_824,
        86_400,
        10_000,
    );
    assert!(valid.is_ok());

    // Zero data limit must fail
    let zero_data = Plan::new(
        PlanId::new("plan-bad"),
        "Bad".to_string(),
        5_000,
        "UGX".to_string(),
        0,
        86_400,
        10_000,
    );
    assert!(matches!(zero_data, Err(DomainError::InvalidPlan)));

    // Zero duration must fail
    let zero_duration = Plan::new(
        PlanId::new("plan-bad"),
        "Bad".to_string(),
        5_000,
        "UGX".to_string(),
        1024,
        0,
        10_000,
    );
    assert!(matches!(zero_duration, Err(DomainError::InvalidPlan)));
}

#[test]
fn subscription_tracks_quota_and_transitions_to_exhausted() {
    let mut sub = Subscription::new(
        SubscriptionId::new("sub-1"),
        "user-1",
        PlanId::new("plan-1gb"),
        1_000,
        100,
        200,
        "momo-ref-1",
    )
    .expect("valid subscription");

    assert_eq!(sub.status(), SubscriptionStatus::Active);
    assert_eq!(sub.remaining_bytes(), 1_000);

    sub.consume_bytes(600, 150).expect("within quota and time");
    assert_eq!(sub.remaining_bytes(), 400);
    assert_eq!(sub.status(), SubscriptionStatus::Active);

    // Consuming remaining bytes exhausts the subscription
    sub.consume_bytes(500, 160).expect("caps at data limit");
    assert_eq!(sub.remaining_bytes(), 0);
    assert_eq!(sub.status(), SubscriptionStatus::Exhausted);

    // Further consumption is rejected
    let err = sub.consume_bytes(1, 161).unwrap_err();
    assert!(matches!(err, DomainError::SubscriptionExhausted(_)));
}

#[test]
fn subscription_rejects_expired_usage() {
    let mut sub = Subscription::new(
        SubscriptionId::new("sub-2"),
        "user-1",
        PlanId::new("plan-1gb"),
        1_000,
        100,
        200,
        "momo-ref-2",
    )
    .expect("valid subscription");

    let err = sub.consume_bytes(10, 200).unwrap_err();
    assert!(matches!(err, DomainError::SubscriptionExpired(_)));
}

#[test]
fn router_egress_eligibility_requires_online_wan_tunnel_capacity_and_fresh_heartbeat() {
    let mut router = RouterRecord::new(
        RouterId::new("rtr-savannah-01").unwrap(),
        "Savannah Fiber 01".to_string(),
        "Kampala - Savannah".to_string(),
        "MikroTik RB5009".to_string(),
        "10.99.1.10".to_string(),
        "mikrotik-routeros".to_string(),
        None,
        None,
        "".to_string(),
        1_000,
        50,
        100,
    )
    .expect("valid router");

    // Newly registered router is pending onboarding and not eligible
    assert_eq!(router.health(), RouterHealth::PendingOnboarding);
    assert!(!router.is_eligible_for_egress(1_010, 60));

    // Apply healthy telemetry
    let telemetry = RouterTelemetry::new(
        router.router_id().clone(),
        RouterHealth::Online,
        true,
        true,
        25,
        10,
        1_010,
    )
    .unwrap();
    router.apply_telemetry(&telemetry);
    assert!(router.is_eligible_for_egress(1_030, 60));

    // Stale heartbeat makes it ineligible
    assert!(!router.is_eligible_for_egress(1_100, 60));

    // WAN down makes it ineligible even if fresh
    let wan_down = RouterTelemetry::new(
        router.router_id().clone(),
        RouterHealth::Failed,
        false,
        true,
        20,
        10,
        1_100,
    )
    .unwrap();
    router.apply_telemetry(&wan_down);
    assert!(!router.is_eligible_for_egress(1_105, 60));
}

use async_trait::async_trait;
use roamnet_api::application::ports::{
    Clock, PaymentVerifier, RouterBootstrapGenerator, VpnProvisioner,
};
use roamnet_api::application::use_cases::connect_vpn::ConnectVpn;
use roamnet_api::application::use_cases::generate_router_bootstrap::GenerateRouterBootstrap;
use roamnet_api::application::use_cases::purchase_subscription::{
    PurchaseSubscription, PurchaseSubscriptionCommand,
};
use roamnet_api::domain::user::{Email, User, UserId};
use roamnet_api::infrastructure::adapters::in_memory::{
    InMemoryPaymentRepository, InMemoryPlanRepository, InMemoryRouterRepository,
    InMemorySubscriptionRepository, InMemoryUserRepository, RecordingEventPublisher,
    SequentialPaymentIdGenerator, SequentialSubscriptionIdGenerator,
};
use roamnet_api::infrastructure::adapters::routeros_bootstrap::RouterOsBootstrapGenerator;
use std::sync::Arc;

struct FixedClock(u64);
impl Clock for FixedClock {
    fn now(&self) -> u64 {
        self.0
    }
}

struct StubVpn;

struct StubPaymentVerifier;

#[async_trait::async_trait]
impl PaymentVerifier for StubPaymentVerifier {
    async fn verify(
        &self,
        _token: &str,
        _amount_cents: u64,
        _currency: &str,
    ) -> Result<String, DomainError> {
        Ok("momo-ug-999".into())
    }
}
#[async_trait]
impl VpnProvisioner for StubVpn {
    async fn provision(&self, user_id: &UserId) -> Result<String, DomainError> {
        Ok(format!("[Interface]\n# peer for {}\n", user_id.as_str()))
    }
    async fn deprovision(&self, _peer_id: &str) -> Result<(), DomainError> {
        Ok(())
    }
}

#[tokio::test]
async fn purchase_subscription_and_connect_vpn_selects_least_loaded_healthy_exit_router() {
    let users = Arc::new(InMemoryUserRepository::default());
    let plans = Arc::new(InMemoryPlanRepository::default());
    let payments = Arc::new(InMemoryPaymentRepository::default());
    let subs = Arc::new(InMemorySubscriptionRepository::default());
    let routers = Arc::new(InMemoryRouterRepository::default());
    let events = Arc::new(RecordingEventPublisher::default());

    use roamnet_api::application::ports::{PlanRepository, RouterRepository, UserRepository};
    users
        .insert(
            &User::new(
                UserId::new("usr-1"),
                Email::new("kampala@roamnet.ug").unwrap(),
                "Kampala User".into(),
            )
            .unwrap(),
        )
        .await
        .unwrap();
    plans
        .insert(
            &Plan::new(
                PlanId::new("plan-1gb"),
                "1 GB Daily".into(),
                5_000,
                "UGX".into(),
                1_073_741_824,
                86_400,
                10_000,
            )
            .unwrap(),
        )
        .await
        .unwrap();

    // Two online routers: rtr-busy (40/50 peers) and rtr-free (5/50 peers)
    let mut busy = RouterRecord::new(
        RouterId::new("rtr-busy").unwrap(),
        "Busy Router".into(),
        "Entebbe".into(),
        "RB5009".into(),
        "10.99.1.2".into(),
        "mikrotik-routeros".into(),
        None,
        None,
        "".into(),
        900,
        50,
        100,
    )
    .unwrap();
    busy.apply_telemetry(
        &RouterTelemetry::new(
            RouterId::new("rtr-busy").unwrap(),
            RouterHealth::Online,
            true,
            true,
            50,
            40,
            1_000,
        )
        .unwrap(),
    );
    let mut free = RouterRecord::new(
        RouterId::new("rtr-free").unwrap(),
        "Free Router".into(),
        "Savannah Kampala".into(),
        "RB5009".into(),
        "10.99.1.3".into(),
        "mikrotik-routeros".into(),
        None,
        None,
        "".into(),
        900,
        50,
        100,
    )
    .unwrap();
    free.apply_telemetry(
        &RouterTelemetry::new(
            RouterId::new("rtr-free").unwrap(),
            RouterHealth::Online,
            true,
            true,
            15,
            5,
            1_000,
        )
        .unwrap(),
    );
    routers.insert(&busy).await.unwrap();
    routers.insert(&free).await.unwrap();

    let clock = Arc::new(FixedClock(1_010));
    let purchase = PurchaseSubscription::new(
        users,
        plans,
        payments,
        subs.clone(),
        Arc::new(SequentialPaymentIdGenerator::default()),
        Arc::new(SequentialSubscriptionIdGenerator::default()),
        clock.clone(),
        events.clone(),
        Arc::new(StubPaymentVerifier),
    );
    let sub = purchase
        .execute(PurchaseSubscriptionCommand {
            user_id: "usr-1".into(),
            plan_id: "plan-1gb".into(),
            payment_token: "momo-ug-999".into(),
        })
        .await
        .unwrap();
    assert_eq!(sub.remaining_bytes(), 1_073_741_824);

    let connect = ConnectVpn::new(subs, routers.clone(), Arc::new(StubVpn), clock, events);
    let conn = connect.execute("usr-1").await.unwrap();
    assert_eq!(conn.exit_router_id, "rtr-free");
    assert!(conn.wireguard_config.contains("peer for usr-1"));

    let generator: Arc<dyn RouterBootstrapGenerator> = Arc::new(RouterOsBootstrapGenerator::new(
        "https://api.roamnet.ug",
        "secret-key",
        "hub.roamnet.ug:51820",
        "HUB_PUB_KEY",
    ));
    let bootstrap = GenerateRouterBootstrap::new(routers, generator)
        .execute("rtr-free")
        .await
        .unwrap();
    assert!(bootstrap.script.contains("/interface wireguard"));
    assert!(bootstrap.script.contains("rtr-free"));
}
