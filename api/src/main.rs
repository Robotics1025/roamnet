//! Composition root. The only place concrete adapters are constructed and injected.

mod application;
mod domain;
mod infrastructure;
mod interfaces;

use application::ports::{
    AgentClient, CredentialRepository, EventPublisher, IdGenerator, PaymentRepository,
    PaymentVerifier, PlanRepository, RadiusProvisioner, RefreshSessionRepository,
    RouterBootstrapGenerator, RouterHeartbeatRepository, SessionDisconnecter, SessionQueryPort,
    SessionRepository, SubscriptionRepository, TokenService, UseCases, UserRepository,
    VpnProvisioner,
};
use application::use_cases::authenticate::{Authenticate, RefreshAuthentication};
use application::use_cases::connect_vpn::ConnectVpn;
use application::use_cases::create_plan::CreatePlan;
use application::use_cases::disconnect_session::DisconnectSession;
use application::use_cases::generate_router_bootstrap::GenerateRouterBootstrap;
use application::use_cases::get_customer_details::GetCustomerDetails;
use application::use_cases::list_payments::ListPayments;
use application::use_cases::list_plans::ListPlans;
use application::use_cases::list_sessions::ListSessions;
use application::use_cases::list_users::ListUsers;
use application::use_cases::provision_network_access::ProvisionNetworkAccess;
use application::use_cases::provision_vpn::ProvisionVpn;
use application::use_cases::purchase_subscription::PurchaseSubscription;
use application::use_cases::record_heartbeat::{ListRouters, RecordHeartbeat, RegisterRouter};
use application::use_cases::record_payment::RecordPayment;
use application::use_cases::register_user::RegisterUser;
use application::use_cases::update_plan::{DeletePlan, UpdatePlan};
use domain::user::{Email, PasswordCredential, User, UserRole};
use infrastructure::adapters::in_memory::{
    InMemoryCredentialRepository, InMemoryPaymentRepository, InMemoryPlanRepository,
    InMemoryRadacctReader, InMemoryRefreshSessionRepository, InMemoryRouterHeartbeatRepository,
    InMemoryRouterRepository, InMemorySubscriptionRepository, InMemoryUserRepository,
    RecordingEventPublisher, SequentialIdGenerator, SequentialPaymentIdGenerator,
    SequentialSubscriptionIdGenerator, SystemClock,
};
use infrastructure::adapters::payments::SandboxPaymentVerifier;
use infrastructure::adapters::radius_provisioner::{PgRadiusMembershipStore, SqlRadiusProvisioner};
use infrastructure::adapters::routeros_bootstrap::RouterOsBootstrapGenerator;
use infrastructure::adapters::security::{Argon2PasswordHasher, JwtTokenService};
use infrastructure::adapters::unconfigured::{
    UnconfiguredAgent, UnconfiguredPaymentVerifier, UnconfiguredRadius, UnconfiguredVpn,
};
use interfaces::http::{AppState, build_router};
use std::sync::Arc;
use std::time::Duration;

#[tokio::main]
async fn main() {
    let config = infrastructure::config::Config::from_env().unwrap_or_else(|error| {
        eprintln!("configuration error: {error}");
        std::process::exit(2);
    });

    let primary_pool = if let Some(database_url) = config.database_url.as_deref() {
        let pool =
            infrastructure::database::connect_pool(database_url, config.database_max_connections)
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

    let radius_pool = if let Some(radius_database_url) = config.radius.database_url.as_deref() {
        Some(
            infrastructure::database::connect_pool(
                radius_database_url,
                config.database_max_connections,
            )
            .await
            .expect("failed to connect to ROAMNET_RADIUS_DATABASE_URL"),
        )
    } else {
        None
    };

    let (session_queries, session_repository): (
        Arc<dyn SessionQueryPort>,
        Arc<dyn SessionRepository>,
    ) = if let Some(radius_pool) = radius_pool.as_ref() {
        let reader = Arc::new(
            infrastructure::adapters::freeradius::FreeRadiusRadacctReader::new(radius_pool.clone()),
        );
        (reader.clone(), reader)
    } else if let Some(pool) = primary_pool.as_ref() {
        let reader = Arc::new(
            infrastructure::adapters::postgres::PostgresUsageSessionRepository::new(pool.clone()),
        );
        (reader.clone(), reader)
    } else {
        let reader = Arc::new(InMemoryRadacctReader::default());
        (reader.clone(), reader)
    };
    let session_disconnecter: Arc<dyn SessionDisconnecter> = match config.radius.disconnect {
        Some(radius_disconnect_config) => Arc::new(
            infrastructure::adapters::freeradius::RadiusSessionDisconnecter::new(
                radius_disconnect_config,
            ),
        ),
        None => Arc::new(infrastructure::adapters::freeradius::UnconfiguredSessionDisconnecter),
    };

    let (
        users,
        credentials,
        refresh_sessions,
        plans,
        payments,
        subscriptions,
        routers,
        router_inventory,
        events,
        session_queries,
        session_repository,
        session_disconnecter,
    ): (
        Arc<dyn UserRepository>,
        Arc<dyn CredentialRepository>,
        Arc<dyn RefreshSessionRepository>,
        Arc<dyn PlanRepository>,
        Arc<dyn PaymentRepository>,
        Arc<dyn SubscriptionRepository>,
        Arc<dyn RouterHeartbeatRepository>,
        Arc<dyn application::ports::RouterRepository>,
        Arc<dyn EventPublisher>,
        Arc<dyn SessionQueryPort>,
        Arc<dyn SessionRepository>,
        Arc<dyn SessionDisconnecter>,
    ) = if let Some(pool) = primary_pool.as_ref() {
        use infrastructure::adapters::postgres::{
            PostgresCredentialRepository, PostgresOutboxPublisher, PostgresPaymentRepository,
            PostgresPlanRepository, PostgresRefreshSessionRepository,
            PostgresRouterHeartbeatRepository, PostgresRouterRepository,
            PostgresSubscriptionRepository, PostgresUserRepository,
        };
        (
            Arc::new(PostgresUserRepository::new(pool.clone())),
            Arc::new(PostgresCredentialRepository::new(pool.clone())),
            Arc::new(PostgresRefreshSessionRepository::new(pool.clone())),
            Arc::new(PostgresPlanRepository::new(pool.clone())),
            Arc::new(PostgresPaymentRepository::new(pool.clone())),
            Arc::new(PostgresSubscriptionRepository::new(pool.clone())),
            Arc::new(PostgresRouterHeartbeatRepository::new(pool.clone())),
            Arc::new(PostgresRouterRepository::new(pool.clone())),
            Arc::new(PostgresOutboxPublisher::new(pool.clone())),
            session_queries,
            session_repository,
            session_disconnecter,
        )
    } else {
        (
            Arc::new(InMemoryUserRepository::default()),
            Arc::new(InMemoryCredentialRepository::default()),
            Arc::new(InMemoryRefreshSessionRepository::default()),
            Arc::new(InMemoryPlanRepository::default()),
            Arc::new(InMemoryPaymentRepository::default()),
            Arc::new(InMemorySubscriptionRepository::default()),
            Arc::new(InMemoryRouterHeartbeatRepository::default()),
            Arc::new(InMemoryRouterRepository::default()),
            Arc::new(RecordingEventPublisher::default()),
            session_queries,
            session_repository,
            session_disconnecter,
        )
    };

    let ids = Arc::new(SequentialIdGenerator::default());
    let clock = Arc::new(SystemClock);
    let password_hasher = Arc::new(Argon2PasswordHasher);
    if let (Ok(email_raw), Ok(password)) = (
        std::env::var("ROAMNET_BOOTSTRAP_ADMIN_EMAIL"),
        std::env::var("ROAMNET_BOOTSTRAP_ADMIN_PASSWORD"),
    ) {
        if password.len() < 12 {
            eprintln!("ROAMNET_BOOTSTRAP_ADMIN_PASSWORD must contain at least 12 characters");
            std::process::exit(2);
        }
        let email = Email::new(&email_raw).expect("invalid bootstrap admin email");
        if users
            .find_by_email(&email)
            .await
            .expect("failed to look up bootstrap admin")
            .is_none()
        {
            let user_id = ids.generate();
            let user = User::new(user_id.clone(), email, "RoamNet Administrator".into())
                .expect("invalid bootstrap admin profile");
            let hash =
                application::ports::PasswordHasher::hash(password_hasher.as_ref(), &password)
                    .await
                    .expect("failed to hash bootstrap admin password");
            users
                .insert(&user)
                .await
                .expect("failed to create bootstrap admin");
            credentials
                .insert(
                    &PasswordCredential::new(user_id, hash, UserRole::Admin)
                        .expect("invalid bootstrap admin credential"),
                )
                .await
                .expect("failed to create bootstrap admin credential");
            eprintln!("Created bootstrap administrator account");
        }
    }
    let radius: Arc<dyn RadiusProvisioner> = if let Some(pool) = radius_pool {
        Arc::new(SqlRadiusProvisioner::new(Arc::new(
            PgRadiusMembershipStore::new(pool),
        )))
    } else {
        Arc::new(UnconfiguredRadius)
    };
    let agent: Arc<dyn AgentClient> = if let Some(base_url) = config.agent_base_url.as_deref() {
        Arc::new(
            infrastructure::adapters::agent_http::HttpAgentClient::new(
                base_url,
                config.agent_api_key.clone(),
                Duration::from_secs(config.agent_timeout_secs),
            )
            .expect("invalid edge agent configuration"),
        )
    } else {
        Arc::new(UnconfiguredAgent)
    };
    let vpn: Arc<dyn VpnProvisioner> =
        match infrastructure::adapters::wireguard::WireGuardConfig::from_env() {
            Ok(Some(wireguard)) => {
                let Some(pool) = primary_pool.clone() else {
                    eprintln!("ROAMNET_WG_INTERFACE requires ROAMNET_DATABASE_URL");
                    std::process::exit(2);
                };
                match infrastructure::adapters::routeros_wireguard::RouterOsWireGuardControl::from_env() {
                    Ok(Some(routeros)) => Arc::new(
                        infrastructure::adapters::wireguard::WireGuardProvisioner::postgres_with_control(
                            wireguard,
                            pool,
                            Arc::new(routeros),
                        ),
                    ),
                    Ok(None) => Arc::new(
                        infrastructure::adapters::wireguard::WireGuardProvisioner::postgres(
                            wireguard, pool,
                        ),
                    ),
                    Err(error) => {
                        eprintln!("configuration error: {error}");
                        std::process::exit(2);
                    }
                }
            }
            Ok(None) => Arc::new(UnconfiguredVpn),
            Err(error) => {
                eprintln!("configuration error: {error}");
                std::process::exit(2);
            }
        };

    let tokens: Arc<dyn TokenService> = Arc::new(
        JwtTokenService::new(config.jwt_secret.as_bytes(), 15 * 60, 30 * 24 * 60 * 60)
            .expect("invalid ROAMNET_JWT_SECRET"),
    );

    let bootstrap_generator: Arc<dyn RouterBootstrapGenerator> =
        Arc::new(RouterOsBootstrapGenerator::new(
            std::env::var("ROAMNET_PUBLIC_API_URL")
                .unwrap_or_else(|_| format!("http://{}", config.bind_addr)),
            config.agent_api_key.clone(),
            std::env::var("ROAMNET_WG_ENDPOINT")
                .unwrap_or_else(|_| "hub.roamnet.local:51820".to_string()),
            std::env::var("ROAMNET_WG_HUB_PUBLIC_KEY")
                .unwrap_or_else(|_| "<HUB_WIREGUARD_PUBLIC_KEY>".to_string()),
        ));

    let (payment_verifier, sandbox_payment_verifier): (
        Arc<dyn PaymentVerifier>,
        Option<Arc<SandboxPaymentVerifier>>,
    ) = {
        let secret = match std::env::var("ROAMNET_PAYMENT_VERIFICATION_SECRET_FILE") {
            Ok(path) => Some(
                std::fs::read_to_string(path)
                    .unwrap_or_else(|_| {
                        eprintln!(
                            "configuration error: cannot read ROAMNET_PAYMENT_VERIFICATION_SECRET_FILE"
                        );
                        std::process::exit(2);
                    })
                    .trim()
                    .to_owned(),
            ),
            Err(_) => std::env::var("ROAMNET_PAYMENT_VERIFICATION_SECRET")
                .ok()
                .map(|s| s.trim().to_owned())
                .filter(|s| !s.is_empty()),
        };
        if let Some(secret) = secret {
            let verifier = Arc::new(
                SandboxPaymentVerifier::new(&secret).unwrap_or_else(|error| {
                    eprintln!("configuration error: {error}");
                    std::process::exit(2);
                }),
            );
            (verifier.clone(), Some(verifier))
        } else {
            (Arc::new(UnconfiguredPaymentVerifier), None)
        }
    };

    let payment_ids = Arc::new(SequentialPaymentIdGenerator::default());
    let subscription_ids = Arc::new(SequentialSubscriptionIdGenerator::default());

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
                credentials.clone(),
                password_hasher,
                tokens.clone(),
                refresh_sessions.clone(),
            )),
            refresh_authentication: Arc::new(RefreshAuthentication::new(
                tokens.clone(),
                refresh_sessions,
            )),
            list_users: Arc::new(ListUsers::new(
                users.clone(),
                credentials.clone(),
                subscriptions.clone(),
                plans.clone(),
            )),
            get_customer_details: Arc::new(GetCustomerDetails::new(
                users.clone(),
                credentials,
                subscriptions.clone(),
                plans.clone(),
                payments.clone(),
            )),
            list_plans: Arc::new(ListPlans::new(plans.clone())),
            create_plan: Arc::new(CreatePlan::new(plans.clone(), events.clone())),
            update_plan: Arc::new(UpdatePlan::new(plans.clone())),
            delete_plan: Arc::new(DeletePlan::new(plans.clone())),
            purchase_subscription: Arc::new(PurchaseSubscription::new(
                users,
                plans,
                payments.clone(),
                subscriptions.clone(),
                payment_ids.clone(),
                subscription_ids,
                clock.clone(),
                events.clone(),
                payment_verifier,
            )),
            record_payment: Arc::new(RecordPayment::new(
                payments.clone(),
                payment_ids,
                clock.clone(),
                events.clone(),
            )),
            list_payments: Arc::new(ListPayments::new(payments)),
            record_heartbeat: Arc::new(RecordHeartbeat::new(
                routers.clone(),
                router_inventory.clone(),
                clock.clone(),
                events.clone(),
            )),
            list_routers: Arc::new(ListRouters::new(routers.clone(), router_inventory.clone())),
            register_router: Arc::new(RegisterRouter::new(
                router_inventory.clone(),
                routers,
                clock.clone(),
                events.clone(),
            )),
            generate_router_bootstrap: Arc::new(GenerateRouterBootstrap::new(
                router_inventory.clone(),
                bootstrap_generator,
            )),
            list_sessions: Arc::new(ListSessions::new(session_queries)),
            disconnect_session: Arc::new(DisconnectSession::new(
                session_repository,
                session_disconnecter,
                clock.clone(),
            )),
            provision_network_access: Arc::new(ProvisionNetworkAccess::new(
                radius,
                agent,
                vpn.clone(),
                events.clone(),
            )),
            provision_vpn: Arc::new(ProvisionVpn::new(vpn.clone())),
            connect_vpn: Arc::new(ConnectVpn::new(
                subscriptions,
                router_inventory,
                vpn,
                clock,
                events,
            )),
        },
        agent_api_key: config.agent_api_key,
        token_service: tokens,
        cors_origins: config.cors_origins,
        max_body_bytes: config.max_body_bytes,
        request_timeout_secs: config.request_timeout_secs,
        rate_limit_per_minute: config.rate_limit_per_minute,
        sandbox_payment_verifier,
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
