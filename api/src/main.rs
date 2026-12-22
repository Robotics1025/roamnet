//! Composition root. The only place concrete adapters are constructed and injected.

mod application;
mod domain;
mod infrastructure;
mod interfaces;

use application::ports::{
    CredentialRepository, EventPublisher, IdGenerator, PaymentRepository, PlanRepository,
    RefreshSessionRepository, RouterHeartbeatRepository, SessionDisconnecter, SessionQueryPort,
    SessionRepository, SubscriptionRepository, TokenService, UseCases, UserRepository,
    VoucherRepository,
};
use application::use_cases::authenticate::{Authenticate, RefreshAuthentication};
use application::use_cases::disconnect_session::DisconnectSession;
use application::use_cases::list_plans::ListPlans;
use application::use_cases::list_sessions::ListSessions;
use application::use_cases::list_users::ListUsers;
use application::use_cases::list_vouchers::ListVouchers;
use application::use_cases::record_heartbeat::{ListRouters, RecordHeartbeat};
use application::use_cases::record_payment::RecordPayment;
use application::use_cases::redeem_voucher::RedeemVoucher;
use application::use_cases::register_user::RegisterUser;
use infrastructure::adapters::in_memory::{
    InMemoryCredentialRepository, InMemoryPaymentRepository, InMemoryPlanRepository,
    InMemoryRadacctReader, InMemoryRefreshSessionRepository, InMemoryRouterHeartbeatRepository,
    InMemorySubscriptionRepository, InMemoryUserRepository, InMemoryVoucherRepository,
    RecordingEventPublisher, SequentialIdGenerator, SequentialPaymentIdGenerator,
    SequentialSubscriptionIdGenerator, SystemClock,
};
use infrastructure::adapters::security::{Argon2PasswordHasher, JwtTokenService};
use interfaces::http::{AppState, build_router};
use std::sync::Arc;
use domain::user::{Email, PasswordCredential, User, UserId, UserRole};

#[tokio::main]
async fn main() {
    let config = infrastructure::config::Config::from_env().unwrap_or_else(|error| {
        eprintln!("configuration error: {error}");
        std::process::exit(2);
    });

    let primary_pool = if let Some(database_url) = config.database_url.as_deref() {
        let pool = infrastructure::database::connect_pool(
            database_url,
            config.database_max_connections,
        )
        .await
        .expect("failed to connect to ROAMNET_DATABASE_URL");
        infrastructure::database::migrate(&pool)
            .await
            .expect("failed to apply PostgreSQL migrations");
        Some(pool)
    } else {
        eprintln!("ROAMNET_DATABASE_URL is unset; using in-memory persistence");
        None
    };

    let (session_queries, session_repository): (
        Arc<dyn SessionQueryPort>,
        Arc<dyn SessionRepository>,
    ) = if let Some(radius_database_url) = config.radius.database_url.as_deref() {
        let radius_pool = infrastructure::database::connect_pool(
            radius_database_url,
            config.database_max_connections,
        )
        .await
        .expect("failed to connect to ROAMNET_RADIUS_DATABASE_URL");
        let reader = Arc::new(
            infrastructure::adapters::freeradius::FreeRadiusRadacctReader::new(radius_pool),
        );
        (reader.clone(), reader)
    } else if let Some(pool) = primary_pool.as_ref() {
        let reader = Arc::new(infrastructure::adapters::postgres::PostgresUsageSessionRepository::new(pool.clone()));
        (reader.clone(), reader)
    } else {
        let reader = Arc::new(InMemoryRadacctReader::default());
        (reader.clone(), reader)
    };
    let session_disconnecter: Arc<dyn SessionDisconnecter> = match config.radius.disconnect {
        Some(radius_disconnect_config) => Arc::new(
            infrastructure::adapters::freeradius::RadiusSessionDisconnecter::new(radius_disconnect_config),
        ),
        None => Arc::new(infrastructure::adapters::freeradius::UnconfiguredSessionDisconnecter),
    };

    let (
        users,
        credentials,
        refresh_sessions,
        vouchers,
        plans,
        payments,
        subscriptions,
        routers,
        events,
        session_queries,
        session_repository,
        session_disconnecter,
    ): (
        Arc<dyn UserRepository>,
        Arc<dyn CredentialRepository>,
        Arc<dyn RefreshSessionRepository>,
        Arc<dyn VoucherRepository>,
        Arc<dyn PlanRepository>,
        Arc<dyn PaymentRepository>,
        Arc<dyn SubscriptionRepository>,
        Arc<dyn RouterHeartbeatRepository>,
        Arc<dyn EventPublisher>,
        Arc<dyn SessionQueryPort>,
        Arc<dyn SessionRepository>,
        Arc<dyn SessionDisconnecter>,
    ) = if let Some(pool) = primary_pool.as_ref() {
        use infrastructure::adapters::postgres::{
            PostgresCredentialRepository, PostgresOutboxPublisher, PostgresPaymentRepository,
            PostgresPlanRepository, PostgresRefreshSessionRepository,
            PostgresRouterHeartbeatRepository, PostgresSubscriptionRepository,
            PostgresUserRepository, PostgresVoucherRepository,
        };
        (
            Arc::new(PostgresUserRepository::new(pool.clone())),

            Arc::new(PostgresCredentialRepository::new(pool.clone())),
            Arc::new(PostgresRefreshSessionRepository::new(pool.clone())),
            Arc::new(PostgresVoucherRepository::new(pool.clone())),
            Arc::new(PostgresPlanRepository::new(pool.clone())),
            Arc::new(PostgresPaymentRepository::new(pool.clone())),
            Arc::new(PostgresSubscriptionRepository::new(pool.clone())),
            Arc::new(PostgresRouterHeartbeatRepository::new(pool.clone())),
            Arc::new(PostgresOutboxPublisher::new(pool.clone())),
            session_queries,
            session_repository,
            session_disconnecter,
        )
    } else {
        eprintln!("ROAMNET_DATABASE_URL is unset; using in-memory persistence");
        let reader = Arc::new(InMemoryRadacctReader::default());
        (
            Arc::new(InMemoryUserRepository::default()),
            Arc::new(InMemoryCredentialRepository::default()),
            Arc::new(InMemoryRefreshSessionRepository::default()),
            Arc::new(InMemoryVoucherRepository::default()),
            Arc::new(InMemoryPlanRepository::default()),
            Arc::new(InMemoryPaymentRepository::default()),
            Arc::new(InMemorySubscriptionRepository::default()),
            Arc::new(InMemoryRouterHeartbeatRepository::default()),
            Arc::new(RecordingEventPublisher::default()),
            reader.clone(),
            reader.clone(),
            Arc::new(infrastructure::adapters::freeradius::UnconfiguredSessionDisconnecter),
        )
    };

    let ids = Arc::new(SequentialIdGenerator::default());
    let clock = Arc::new(SystemClock);
    let password_hasher = Arc::new(Argon2PasswordHasher);
    if let (Ok(email_raw), Ok(password)) = (std::env::var("ROAMNET_BOOTSTRAP_ADMIN_EMAIL"), std::env::var("ROAMNET_BOOTSTRAP_ADMIN_PASSWORD")) {
        if password.len() < 12 {
            eprintln!("ROAMNET_BOOTSTRAP_ADMIN_PASSWORD must contain at least 12 characters");
            std::process::exit(2);
        }
        let email = Email::new(&email_raw).expect("invalid bootstrap admin email");
        if users.find_by_email(&email).await.expect("failed to look up bootstrap admin").is_none() {
            let user_id = ids.generate();
            let user = User::new(user_id.clone(), email, "RoamNet Administrator".into()).expect("invalid bootstrap admin profile");
            let hash = application::ports::PasswordHasher::hash(password_hasher.as_ref(), &password).await.expect("failed to hash bootstrap admin password");
            users.insert(&user).await.expect("failed to create bootstrap admin");
            credentials.insert(&PasswordCredential::new(user_id, hash, UserRole::Admin).expect("invalid bootstrap admin credential")).await.expect("failed to create bootstrap admin credential");
            eprintln!("Created bootstrap administrator account");
        }
    }
    let tokens: Arc<dyn TokenService> = Arc::new(
        JwtTokenService::new(config.jwt_secret.as_bytes(), 15 * 60, 30 * 24 * 60 * 60)
            .expect("invalid ROAMNET_JWT_SECRET"),
    );

    let state = Arc::new(AppState {
        use_cases: UseCases {
            register_user: Arc::new(RegisterUser::new(
                users.clone(),
                credentials.clone(),
                password_hasher.clone(),
                ids.clone(),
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
                events,
            )),
            list_routers: Arc::new(ListRouters::new(routers)),
            list_sessions: Arc::new(ListSessions::new(session_queries)),
            disconnect_session: Arc::new(DisconnectSession::new(
                session_repository,
                session_disconnecter,
                clock,
            )),
        },
        agent_api_key: config.agent_api_key,
        token_service: tokens,
        cors_origins: config.cors_origins,
        max_body_bytes: config.max_body_bytes,
        request_timeout_secs: config.request_timeout_secs,
        rate_limit_per_minute: config.rate_limit_per_minute,
    });

    let listener = tokio::net::TcpListener::bind(config.bind_addr)
        .await
        .unwrap_or_else(|error| {
            eprintln!("failed to bind API listener: {error}");
            std::process::exit(1);
        });
    let local_addr = listener
        .local_addr()
        .expect("bound listener has local address");
    println!("roamnet-api listening on {local_addr}");
    axum::serve(
        listener,
        build_router(state).into_make_service_with_connect_info::<std::net::SocketAddr>(),
    )
    .await
    .unwrap_or_else(|error| {
        eprintln!("API server failed: {error}");
        std::process::exit(1);
    });
}
