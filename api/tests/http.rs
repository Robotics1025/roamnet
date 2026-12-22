//! End-to-end HTTP integration tests over a real loopback TCP socket (no external crates).

use std::sync::Arc;

use roamnet_api::application::ports::{
    CredentialRepository, PasswordHasher, PaymentRepository, PlanRepository,
    RefreshSessionRepository, RouterHeartbeatRepository, SessionDisconnecter, SessionQueryPort,
    SessionRepository, SubscriptionRepository, TokenService, UseCases, UserRepository,
    VoucherRepository,
};
use roamnet_api::application::use_cases::authenticate::{Authenticate, RefreshAuthentication};
use roamnet_api::application::use_cases::disconnect_session::DisconnectSession;
use roamnet_api::application::use_cases::list_plans::ListPlans;
use roamnet_api::application::use_cases::list_sessions::ListSessions;
use roamnet_api::application::use_cases::list_users::ListUsers;
use roamnet_api::application::use_cases::list_vouchers::ListVouchers;
use roamnet_api::application::use_cases::record_heartbeat::{ListRouters, RecordHeartbeat};
use roamnet_api::application::use_cases::record_payment::RecordPayment;
use roamnet_api::application::use_cases::redeem_voucher::RedeemVoucher;
use roamnet_api::application::use_cases::register_user::RegisterUser;
use roamnet_api::domain::billing::plan::{Plan, PlanId};
use roamnet_api::domain::billing::voucher::{Voucher, VoucherCode};
use roamnet_api::domain::usage::{AccountingSession, SessionId, UsageCounters};
use roamnet_api::domain::user::{UserId, UserRole};
use roamnet_api::infrastructure::adapters::in_memory::{
    InMemoryCredentialRepository, InMemoryPaymentRepository, InMemoryPlanRepository,
    InMemoryRadacctReader, InMemoryRefreshSessionRepository, InMemoryRouterHeartbeatRepository,
    InMemorySubscriptionRepository, InMemoryUserRepository, InMemoryVoucherRepository,
    RecordingEventPublisher, SequentialIdGenerator, SequentialPaymentIdGenerator,
    SequentialSubscriptionIdGenerator, SystemClock,
};
use roamnet_api::infrastructure::adapters::security::{Argon2PasswordHasher, JwtTokenService};
use roamnet_api::interfaces::http::{AppState, build_router};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

async fn spawn_server(agent_api_key: Option<&str>) -> (std::net::SocketAddr, String, String) {
    let users: Arc<dyn UserRepository> = Arc::new(InMemoryUserRepository::default());
    let credentials: Arc<dyn CredentialRepository> =
        Arc::new(InMemoryCredentialRepository::default());
    let refresh_sessions: Arc<dyn RefreshSessionRepository> =
        Arc::new(InMemoryRefreshSessionRepository::default());
    let password_hasher: Arc<dyn PasswordHasher> = Arc::new(Argon2PasswordHasher);
    let tokens: Arc<dyn TokenService> = Arc::new(
        JwtTokenService::new(b"test-http-jwt-secret-long-enough-for-hmac", 900, 86_400).unwrap(),
    );
    let admin_token = tokens
        .issue(&UserId::new("admin-test-user"), UserRole::Admin)
        .await
        .unwrap()
        .pair
        .access_token;
    let customer_token = tokens
        .issue(&UserId::new("customer-test-user"), UserRole::Customer)
        .await
        .unwrap()
        .pair
        .access_token;
    let plan = Plan::new(PlanId::new("plan-1"), "Roam 20 GB".into(), 1800).unwrap();
    let plans: Arc<dyn PlanRepository> =
        Arc::new(InMemoryPlanRepository::default().with_plan(plan));
    let vouchers: Arc<dyn VoucherRepository> = Arc::new(InMemoryVoucherRepository::default());
    vouchers
        .save(
            &Voucher::new(
                VoucherCode::new("ROAM-2026").unwrap(),
                PlanId::new("plan-1"),
                None,
            )
            .unwrap(),
        )
        .await
        .unwrap();
    let payments: Arc<dyn PaymentRepository> = Arc::new(InMemoryPaymentRepository::default());
    let subscriptions: Arc<dyn SubscriptionRepository> =
        Arc::new(InMemorySubscriptionRepository::default());
    let routers: Arc<dyn RouterHeartbeatRepository> =
        Arc::new(InMemoryRouterHeartbeatRepository::default());
    let events = Arc::new(RecordingEventPublisher::default());
    let clock = Arc::new(SystemClock);
    let session_reader = Arc::new(InMemoryRadacctReader::default().with_sessions(vec![
        AccountingSession::new(
            SessionId::new("radacct-session-1").unwrap(),
            "alice@example.com",
            Some("192.0.2.1".into()),
            Some("10.0.0.2".into()),
            1_700_000_000,
            None,
            UsageCounters::new(1_024, 2_048),
        ).unwrap(),
        AccountingSession::new(
            SessionId::new("radacct-session-stopped").unwrap(),
            "bob@example.com",
            Some("192.0.2.2".into()),
            Some("10.0.0.3".into()),
            1_700_000_000,
            Some(1_700_000_500),
            UsageCounters::new(500, 700),
        ).unwrap(),
    ]));
    let session_queries: Arc<dyn SessionQueryPort> = session_reader.clone();
    let session_repository: Arc<dyn SessionRepository> = session_reader.clone();
    let session_disconnecter: Arc<dyn SessionDisconnecter> = session_reader.clone();

    let state = Arc::new(AppState {
        use_cases: UseCases {
            register_user: Arc::new(RegisterUser::new(
                users.clone(),
                credentials.clone(),
                password_hasher.clone(),
                Arc::new(SequentialIdGenerator::default()),
                events.clone(),
            )),
            authenticate: Arc::new(Authenticate::new(
                users.clone(),
                credentials,
                password_hasher,
                tokens.clone(),
                refresh_sessions.clone(),
            )),
            refresh_authentication: Arc::new(RefreshAuthentication::new(tokens.clone(), refresh_sessions)),
            list_users: Arc::new(ListUsers::new(users)),
            list_plans: Arc::new(ListPlans::new(plans.clone())),
            list_vouchers: Arc::new(ListVouchers::new(vouchers.clone())),
            redeem_voucher: Arc::new(RedeemVoucher::new(
                vouchers,
                plans,
                subscriptions,
                Arc::new(SequentialSubscriptionIdGenerator::default()),
                clock.clone(),
                events.clone(),
            )),
            record_payment: Arc::new(RecordPayment::new(
                payments,
                Arc::new(SequentialPaymentIdGenerator::default()),
                clock.clone(),
                events.clone(),
            )),
            record_heartbeat: Arc::new(RecordHeartbeat::new(
                routers.clone(),
                clock.clone(),
                events.clone(),
            )),
            list_routers: Arc::new(ListRouters::new(routers)),
            list_sessions: Arc::new(ListSessions::new(session_queries)),
            disconnect_session: Arc::new(DisconnectSession::new(
                session_repository,
                session_disconnecter,
                clock,
            )),
        },
        agent_api_key: agent_api_key.unwrap_or_default().to_string(),
        token_service: tokens,
        cors_origins: vec!["http://localhost:3000".to_string()],
        max_body_bytes: 65_536,
        request_timeout_secs: 5,
        rate_limit_per_minute: 120,
    });

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move {
        axum::serve(listener, build_router(state)).await.unwrap();
    });
    (addr, admin_token, customer_token)
}

async fn http(
    addr: std::net::SocketAddr,
    method: &str,
    path: &str,
    headers: &[(&str, &str)],
    body: Option<&str>,
) -> (u16, String) {
    let mut stream = TcpStream::connect(addr).await.unwrap();
    let payload = body.unwrap_or("");
    let mut req = format!("{method} {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n");
    for (k, v) in headers {
        req.push_str(&format!("{k}: {v}\r\n"));
    }
    if body.is_some() {
        req.push_str(&format!(
            "Content-Type: application/json\r\nContent-Length: {}\r\n",
            payload.len()
        ));
    }
    req.push_str("\r\n");
    req.push_str(payload);

    stream.write_all(req.as_bytes()).await.unwrap();
    let mut raw = String::new();
    stream.read_to_string(&mut raw).await.unwrap();
    let status: u16 = raw
        .lines()
        .next()
        .unwrap()
        .split_whitespace()
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();
    let resp_body = raw.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
    (status, resp_body)
}

#[tokio::test]
async fn http_routes_cover_billing_and_agent_heartbeat() {
    let (addr, admin_token, customer_token) = spawn_server(Some("lab-secret-key")).await;

    let (status, body) = http(addr, "GET", "/health", &[], None).await;
    assert_eq!(status, 200);
    assert!(body.contains("roamnet-api"));

    let (status, body) = http(addr, "GET", "/ready", &[], None).await;
    assert_eq!(status, 200);
    assert!(body.contains("ready"));

    let (status, body) = http(addr, "GET", "/routers", &[], None).await;
    assert_eq!(status, 401);
    assert!(body.contains("unauthorized"));
    let legacy_shared_secret = [("Authorization", "Bearer test-admin-token-0123456789012345")];
    let (status, _) = http(addr, "GET", "/routers", &legacy_shared_secret, None).await;
    assert_eq!(status, 401);
    let customer_header = format!("Bearer {customer_token}");
    let customer = [("Authorization", customer_header.as_str())];
    let (status, _) = http(addr, "GET", "/routers", &customer, None).await;
    assert_eq!(status, 401);

    let (status, body) = http(
        addr,
        "POST",
        "/users",
        &[],
        Some(r#"{"email":"alice@example.com","display_name":"Alice","password":"secret123"}"#),
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.contains("usr-1"));

    let (status, _) = http(
        addr,
        "POST",
        "/auth/login",
        &[],
        Some(r#"{"email":"alice@example.com","password":"wrong-password"}"#),
    )
    .await;
    assert_eq!(status, 401);

    let (status, body) = http(
        addr,
        "POST",
        "/auth/login",
        &[],
        Some(r#"{"email":"alice@example.com","password":"secret123"}"#),
    )
    .await;
    assert_eq!(status, 200);
    let login: serde_json::Value = serde_json::from_str(&body).unwrap();
    let refresh_token = login["refresh_token"].as_str().unwrap();
    let refresh_body = serde_json::json!({"refresh_token": refresh_token}).to_string();
    let (status, rotated_body) =
        http(addr, "POST", "/auth/refresh", &[], Some(&refresh_body)).await;
    assert_eq!(status, 200);
    assert!(rotated_body.contains("access_token"));
    let (status, _) = http(addr, "POST", "/auth/refresh", &[], Some(&refresh_body)).await;
    assert_eq!(status, 401);

    let (status, body) = http(addr, "GET", "/plans", &[], None).await;
    assert_eq!(status, 200);
    assert!(body.contains("Roam 20 GB"));

    let (status, body) = http(
        addr,
        "POST",
        "/vouchers/redeem",
        &[(
            "Authorization",
            "Bearer test-customer-token-0123456789012345",
        )],
        Some(r#"{"user_id":"usr-1","code":"ROAM-2026"}"#),
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.contains("sub-1"));

    let (status, body) = http(
        addr,
        "POST",
        "/payments",
        &[("Authorization", "Bearer test-admin-token-0123456789012345")],
        Some(r#"{"user_id":"usr-1","amount_cents":1800,"currency":"USD","reference":"ref-1"}"#),
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.contains("pay-1"));

    // Agent heartbeat fails closed when API key is wrong or missing.
    let (status, _) = http(
        addr,
        "POST",
        "/agent/heartbeat",
        &[],
        Some(r#"{"router_id":"roamnet-chr","status":"online"}"#),
    )
    .await;
    assert_eq!(status, 401);

    let (status, body) = http(
        addr,
        "POST",
        "/agent/heartbeat",
        &[("X-API-Key", "lab-secret-key")],
        Some(r#"{"router_id":"roamnet-chr","status":"online"}"#),
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.contains("roamnet-chr"));

    let (status, body) = http(
        addr,
        "GET",
        "/routers",
        &[("Authorization", "Bearer test-admin-token-0123456789012345")],
        None,
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.contains("online"));
}

#[tokio::test]
async fn session_routes_paginate_disconnect_and_map_errors() {
    let addr = spawn_server(Some("lab-secret-key")).await;
    let admin = [("Authorization", "Bearer test-admin-token-0123456789012345")];

    let (status, body) = http(
        addr,
        "GET",
        "/sessions?page=1&page_size=1&status=active",
        &admin,
        None,
    )
    .await;
    assert_eq!(status, 200);
    assert!(body.contains("radacct-session-1"));
    assert!(body.contains("\"total_items\":1"));
    assert!(body.contains("\"total_bytes\":3072"));

    let (status, _) = http(addr, "GET", "/sessions?page=0", &admin, None).await;
    assert_eq!(status, 400);
    let (status, _) = http(addr, "GET", "/sessions?status=unknown", &admin, None).await;
    assert_eq!(status, 400);

    let (status, body) = http(
        addr,
        "POST",
        "/sessions/radacct-session-1/disconnect",
        &admin,
        None,
    )
    .await;
    assert_eq!(status, 202);
    assert!(body.contains("disconnect_requested"));

    let (status, _) = http(
        addr,
        "POST",
        "/sessions/radacct-session-stopped/disconnect",
        &admin,
        None,
    )
    .await;
    assert_eq!(status, 409);

    let (status, _) = http(addr, "POST", "/sessions/missing/disconnect", &admin, None).await;
    assert_eq!(status, 404);
}

#[tokio::test]
async fn agent_heartbeat_fails_closed_when_unconfigured() {
    let addr = spawn_server(None).await;
    let (status, _) = http(
        addr,
        "POST",
        "/agent/heartbeat",
        &[("X-API-Key", "anything")],
        Some(r#"{"router_id":"roamnet-chr","status":"online"}"#),
    )
    .await;
    assert_eq!(status, 401);
}

#[tokio::test]
async fn http_guards_enforce_origins_body_limits_and_json_errors() {
    let addr = spawn_server(Some("lab-secret-key")).await;

    let (status, body) = http(
        addr,
        "GET",
        "/plans",
        &[("Origin", "https://unapproved.example")],
        None,
    )
    .await;
    assert_eq!(status, 403);
    assert!(body.contains("origin not allowed"));

    let oversized = format!("{{\"display_name\":\"{}\"}}", "x".repeat(70_000));
    let (status, body) = http(addr, "POST", "/users", &[], Some(&oversized)).await;
    assert_eq!(status, 413);
    assert!(body.contains("request body too large"));

    let (status, body) = http(addr, "GET", "/does-not-exist", &[], None).await;
    assert_eq!(status, 404);
    assert!(body.contains("not found"));
}
