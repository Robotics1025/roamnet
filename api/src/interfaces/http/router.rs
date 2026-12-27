use std::collections::HashMap;
use std::net::SocketAddr;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use axum::body::{Body, to_bytes};
use axum::extract::{ConnectInfo, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, Request, Response, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::IntoResponse;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::application::ports::{AgentProvisioningCommand, UseCases};
use crate::application::use_cases::authenticate::AuthenticateCommand;
use crate::application::use_cases::create_plan::CreatePlanCommand;
use crate::application::use_cases::list_sessions::ListSessionsQuery;
use crate::application::use_cases::provision_network_access::ProvisionNetworkAccessCommand;
use crate::application::use_cases::purchase_subscription::PurchaseSubscriptionCommand;
use crate::application::use_cases::record_heartbeat::RecordHeartbeatCommand;
use crate::application::use_cases::record_payment::RecordPaymentCommand;
use crate::application::use_cases::register_user::RegisterUserCommand;
use crate::application::use_cases::update_plan::UpdatePlanCommand;
use crate::domain::auth::TokenKind;
use crate::domain::error::DomainError;
use crate::domain::user::UserRole;
use crate::interfaces::http::dto::{
    AgentHeartbeatRequest, ApiError, ConnectVpnResponse, CreatePlanRequest, CustomerDetailResponse,
    CustomerSubscriptionResponse, DeployRouterSshRequest, DeployRouterSshResponse,
    DisconnectSessionResponse, HealthResponse, ListSessionsRequest, LoginRequest, PaymentResponse,
    PlanResponse, ProvisionNetworkAccessRequest, ProvisionNetworkAccessResponse,
    ProvisionRouterAccessRequest, ProvisionRouterAccessResponse, ProvisionVpnResponse,
    PurchaseSubscriptionRequest, PurchaseSubscriptionResponse, RecordPaymentRequest,
    RecordPaymentResponse, RefreshTokenRequest, RegisterRouterRequest, RegisterUserRequest,
    RegisteredUserResponse, RouterBootstrapResponse, RouterHeartbeatResponse, RouterResponse,
    SandboxMomoChargeRequest, SandboxMomoChargeResponse, SessionPageResponse, SessionResponse,
    TokenResponse, UpdatePlanRequest, UsageCountersResponse, UserResponse,
};

#[derive(Clone)]
pub struct AppState {
    pub use_cases: UseCases,
    pub agent_api_key: String,
    pub token_service: Arc<dyn crate::application::ports::TokenService>,
    pub cors_origins: Vec<String>,
    pub max_body_bytes: usize,
    pub request_timeout_secs: u64,
    pub rate_limit_per_minute: u32,
    pub sandbox_payment_verifier:
        Option<Arc<crate::infrastructure::adapters::payments::SandboxPaymentVerifier>>,
}

type ApiResult<T> = Result<Json<T>, (StatusCode, Json<ApiError>)>;

#[derive(Clone)]
struct GuardState {
    app: Arc<AppState>,
    rate_windows: Arc<Mutex<HashMap<String, RateWindow>>>,
}

struct RateWindow {
    started_at: Instant,
    requests: u32,
}

fn map_error(err: DomainError) -> (StatusCode, Json<ApiError>) {
    let status = match &err {
        DomainError::InvalidEmail(_)
        | DomainError::InvalidDisplayName
        | DomainError::InvalidPlan
        | DomainError::InvalidSubscription
        | DomainError::InvalidPayment(_)
        | DomainError::InvalidRouterHeartbeat(_)
        | DomainError::InvalidUsage(_)
        | DomainError::InvalidSession(_)
        | DomainError::InvalidSessionStatus(_)
        | DomainError::InvalidPagination(_)
        | DomainError::PlanInactive(_) => StatusCode::BAD_REQUEST,
        DomainError::Unauthorized(_) | DomainError::InvalidCredentials => StatusCode::UNAUTHORIZED,
        DomainError::UserAlreadyExists(_)
        | DomainError::AlreadyProvisioned(_)
        | DomainError::SessionNotActive(_) => StatusCode::CONFLICT,
        DomainError::SubscriptionExhausted(_) | DomainError::SubscriptionExpired(_) => {
            StatusCode::PAYMENT_REQUIRED
        }
        DomainError::UserNotFound(_)
        | DomainError::PlanNotFound(_)
        | DomainError::SubscriptionNotFound(_)
        | DomainError::RouterNotFound(_)
        | DomainError::SessionNotFound(_) => StatusCode::NOT_FOUND,
        DomainError::DisconnectFailed(_) => StatusCode::BAD_GATEWAY,
        DomainError::NotConfigured(_) | DomainError::NoHealthyExitRouter => {
            StatusCode::SERVICE_UNAVAILABLE
        }
        DomainError::Persistence(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    let message = match status {
        StatusCode::INTERNAL_SERVER_ERROR => "internal server error".to_string(),
        StatusCode::UNAUTHORIZED => "unauthorized".to_string(),
        StatusCode::SERVICE_UNAVAILABLE => err.to_string(),
        _ => err.to_string(),
    };
    (status, Json(ApiError { error: message }))
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "roamnet-api",
    })
}

async fn readiness() -> Json<HealthResponse> {
    // Startup validates required credentials and initializes the configured persistence adapter.
    // External dependency checks (for example, PostgreSQL) happen before the listener is bound.
    Json(HealthResponse {
        status: "ready",
        service: "roamnet-api",
    })
}

async fn register_user(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterUserRequest>,
) -> ApiResult<RegisteredUserResponse> {
    let id = state
        .use_cases
        .register_user
        .execute(RegisterUserCommand {
            email: req.email,
            display_name: req.display_name,
            password: req.password,
        })
        .await
        .map_err(map_error)?;
    Ok(Json(RegisteredUserResponse {
        id: id.as_str().to_string(),
    }))
}

async fn login(
    State(state): State<Arc<AppState>>,
    Json(req): Json<LoginRequest>,
) -> ApiResult<TokenResponse> {
    let pair = state
        .use_cases
        .authenticate
        .execute(AuthenticateCommand {
            email: req.email,
            password: req.password,
        })
        .await
        .map_err(map_error)?;
    Ok(Json(TokenResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        token_type: "Bearer",
        expires_in: pair.expires_in_seconds,
    }))
}

async fn refresh_tokens(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RefreshTokenRequest>,
) -> ApiResult<TokenResponse> {
    let pair = state
        .use_cases
        .refresh_authentication
        .execute(&req.refresh_token)
        .await
        .map_err(map_error)?;
    Ok(Json(TokenResponse {
        access_token: pair.access_token,
        refresh_token: pair.refresh_token,
        token_type: "Bearer",
        expires_in: pair.expires_in_seconds,
    }))
}

async fn list_users(State(state): State<Arc<AppState>>) -> ApiResult<Vec<UserResponse>> {
    let users = state
        .use_cases
        .list_users
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        users
            .into_iter()
            .map(|u| UserResponse {
                id: u.user.id().as_str().to_string(),
                email: u.user.email().as_str().to_string(),
                display_name: u.user.display_name().to_string(),
                role: match u.role {
                    UserRole::Admin => "admin",
                    UserRole::Support => "support",
                    UserRole::Customer => "customer",
                },
                status: if u.has_active_subscription {
                    "active"
                } else {
                    "pending"
                },
                active_plan: u.active_plan,
            })
            .collect(),
    ))
}

async fn get_customer_details(
    State(state): State<Arc<AppState>>,
    Path(user_id): Path<String>,
) -> ApiResult<CustomerDetailResponse> {
    let details = state
        .use_cases
        .get_customer_details
        .execute(&user_id)
        .await
        .map_err(map_error)?;
    Ok(Json(CustomerDetailResponse {
        id: details.user.id().as_str().to_string(),
        email: details.user.email().as_str().to_string(),
        display_name: details.user.display_name().to_string(),
        role: match details.role {
            UserRole::Admin => "admin",
            UserRole::Support => "support",
            UserRole::Customer => "customer",
        },
        active_subscription: details.active_subscription.map(|(sub, plan)| {
            CustomerSubscriptionResponse {
                subscription_id: sub.id().as_str().to_string(),
                plan_id: sub.plan_id().as_str().to_string(),
                plan_name: plan.as_ref().map(|p| p.name().to_string()),
                duration_seconds: plan.as_ref().map(|p| p.duration_seconds()),
                expires_at: sub.expires_at(),
                status: sub.status().as_str().to_string(),
            }
        }),
        payments: details
            .payments
            .into_iter()
            .map(|p| PaymentResponse {
                id: p.id().as_str().to_string(),
                user_id: p.user_id().to_string(),
                amount_cents: p.amount_cents(),
                currency: p.currency().to_string(),
                reference: p.reference().to_string(),
                status: p.status().as_str().to_string(),
                recorded_at: p.recorded_at(),
            })
            .collect(),
    }))
}

async fn list_plans(State(state): State<Arc<AppState>>) -> ApiResult<Vec<PlanResponse>> {
    let plans = state
        .use_cases
        .list_plans
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        plans
            .into_iter()
            .map(|p| PlanResponse {
                id: p.id().as_str().to_string(),
                name: p.name().to_string(),
                price_cents: p.price_cents(),
                currency: p.currency().to_string(),
                data_limit_bytes: p.data_limit_bytes(),
                duration_seconds: p.duration_seconds(),
                speed_limit_kbps: p.speed_limit_kbps(),
                active: p.is_active(),
            })
            .collect(),
    ))
}

async fn create_plan(
    State(state): State<Arc<AppState>>,
    Json(req): Json<CreatePlanRequest>,
) -> ApiResult<PlanResponse> {
    let plan = state
        .use_cases
        .create_plan
        .execute(CreatePlanCommand {
            name: req.name,
            price_cents: req.price_cents,
            currency: req.currency.unwrap_or_else(|| "UGX".to_string()),
            data_limit_bytes: req.data_limit_bytes.unwrap_or(1_099_511_627_776),
            duration_seconds: req.duration_seconds.unwrap_or(86_400),
            speed_limit_kbps: req.speed_limit_kbps.unwrap_or(10_000),
        })
        .await
        .map_err(map_error)?;
    Ok(Json(PlanResponse {
        id: plan.id().as_str().to_string(),
        name: plan.name().to_string(),
        price_cents: plan.price_cents(),
        currency: plan.currency().to_string(),
        data_limit_bytes: plan.data_limit_bytes(),
        duration_seconds: plan.duration_seconds(),
        speed_limit_kbps: plan.speed_limit_kbps(),
        active: plan.is_active(),
    }))
}

async fn update_plan(
    State(state): State<Arc<AppState>>,
    Path(plan_id): Path<String>,
    Json(req): Json<UpdatePlanRequest>,
) -> ApiResult<PlanResponse> {
    let plan = state
        .use_cases
        .update_plan
        .execute(UpdatePlanCommand {
            plan_id,
            name: req.name,
            price_cents: req.price_cents,
            currency: req.currency.unwrap_or_else(|| "UGX".to_string()),
            data_limit_bytes: req.data_limit_bytes.unwrap_or(1_099_511_627_776),
            duration_seconds: req.duration_seconds.unwrap_or(86_400),
            speed_limit_kbps: req.speed_limit_kbps.unwrap_or(10_000),
            active: req.active.unwrap_or(true),
        })
        .await
        .map_err(map_error)?;
    Ok(Json(PlanResponse {
        id: plan.id().as_str().to_string(),
        name: plan.name().to_string(),
        price_cents: plan.price_cents(),
        currency: plan.currency().to_string(),
        data_limit_bytes: plan.data_limit_bytes(),
        duration_seconds: plan.duration_seconds(),
        speed_limit_kbps: plan.speed_limit_kbps(),
        active: plan.is_active(),
    }))
}

async fn delete_plan(
    State(state): State<Arc<AppState>>,
    Path(plan_id): Path<String>,
) -> Result<StatusCode, (StatusCode, Json<ApiError>)> {
    state
        .use_cases
        .delete_plan
        .execute(&plan_id)
        .await
        .map_err(map_error)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn purchase_subscription(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
    Json(req): Json<PurchaseSubscriptionRequest>,
) -> ApiResult<PurchaseSubscriptionResponse> {
    let token = bearer(&headers).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                error: "unauthorized".into(),
            }),
        )
    })?;
    let claims = state
        .token_service
        .verify(token, TokenKind::Access)
        .await
        .map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    error: "unauthorized".into(),
                }),
            )
        })?;
    let user_id = if claims.role == UserRole::Admin {
        req.user_id
            .unwrap_or_else(|| claims.subject.as_str().to_string())
    } else {
        claims.subject.as_str().to_string()
    };

    let sub = state
        .use_cases
        .purchase_subscription
        .execute(PurchaseSubscriptionCommand {
            user_id,
            plan_id: req.plan_id,
            payment_token: req.payment_token,
        })
        .await
        .map_err(map_error)?;
    Ok(Json(PurchaseSubscriptionResponse {
        subscription_id: sub.id().as_str().to_string(),
        plan_id: sub.plan_id().as_str().to_string(),
        data_limit_bytes: sub.data_limit_bytes(),
        remaining_bytes: sub.remaining_bytes(),
        expires_at: sub.expires_at(),
        status: sub.status().as_str().to_string(),
    }))
}

async fn sandbox_momo_charge(
    State(state): State<Arc<AppState>>,
    Json(req): Json<SandboxMomoChargeRequest>,
) -> ApiResult<SandboxMomoChargeResponse> {
    let verifier = state.sandbox_payment_verifier.as_ref().ok_or_else(|| {
        map_error(DomainError::NotConfigured(
            "sandbox Mobile Money is not enabled".into(),
        ))
    })?;
    let (reference, payment_token) = verifier
        .charge(&req.phone, req.amount_cents, &req.currency)
        .map_err(map_error)?;
    Ok(Json(SandboxMomoChargeResponse {
        reference,
        payment_token,
    }))
}

async fn list_payments(State(state): State<Arc<AppState>>) -> ApiResult<Vec<PaymentResponse>> {
    let payments = state
        .use_cases
        .list_payments
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        payments
            .into_iter()
            .map(|p| PaymentResponse {
                id: p.id().as_str().to_string(),
                user_id: p.user_id().to_string(),
                amount_cents: p.amount_cents(),
                currency: p.currency().to_string(),
                reference: p.reference().to_string(),
                status: p.status().as_str().to_string(),
                recorded_at: p.recorded_at(),
            })
            .collect(),
    ))
}

async fn record_payment(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RecordPaymentRequest>,
) -> ApiResult<RecordPaymentResponse> {
    let payment_id = state
        .use_cases
        .record_payment
        .execute(RecordPaymentCommand {
            user_id: req.user_id,
            amount_cents: req.amount_cents,
            currency: req.currency,
            reference: req.reference,
        })
        .await
        .map_err(map_error)?;
    Ok(Json(RecordPaymentResponse {
        payment_id: payment_id.as_str().to_string(),
    }))
}

async fn agent_heartbeat(
    State(state): State<Arc<AppState>>,
    Json(req): Json<AgentHeartbeatRequest>,
) -> ApiResult<RouterHeartbeatResponse> {
    let heartbeat = state
        .use_cases
        .record_heartbeat
        .execute(RecordHeartbeatCommand {
            router_id: req.router_id,
            status: req.status,
            wan_up: req.wan_up.unwrap_or(true),
            tunnel_up: req.tunnel_up.unwrap_or(true),
            cpu_percent: req.cpu_percent.unwrap_or(0),
            active_peers: req.active_peers.unwrap_or(0),
        })
        .await
        .map_err(map_error)?;
    Ok(Json(RouterHeartbeatResponse {
        router_id: heartbeat.router_id().as_str().to_string(),
        status: heartbeat.status().as_str().to_string(),
        seen_at: heartbeat.seen_at(),
    }))
}

async fn provision_network_access(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ProvisionNetworkAccessRequest>,
) -> ApiResult<ProvisionNetworkAccessResponse> {
    let result = state
        .use_cases
        .provision_network_access
        .execute(ProvisionNetworkAccessCommand {
            router_id: req.router_id,
            user_id: req.user_id,
            subscription_id: req.subscription_id,
            hotspot_username: req.hotspot_username,
            hotspot_password: req.hotspot_password,
            hotspot_profile: req.hotspot_profile,
            queue_target: req.queue_target,
            queue_max_limit: req.queue_max_limit,
        })
        .await
        .map_err(map_error)?;
    Ok(Json(ProvisionNetworkAccessResponse {
        subscription_id: result.subscription_id,
        peer_config: result.peer_key,
    }))
}

async fn provision_router_access(
    State(state): State<Arc<AppState>>,
    Path(router_id): Path<String>,
    Json(req): Json<ProvisionRouterAccessRequest>,
) -> ApiResult<ProvisionRouterAccessResponse> {
    state
        .use_cases
        .provision_network_access
        .apply_to_router(AgentProvisioningCommand {
            router_id: router_id.clone(),
            user_id: req.user_id,
            subscription_id: req.subscription_id,
            hotspot_username: req.hotspot_username,
            hotspot_password: req.hotspot_password,
            hotspot_profile: req.hotspot_profile,
            queue_target: req.queue_target,
            queue_max_limit: req.queue_max_limit,
            vpn_source: "rust_wireguard".into(),
        })
        .await
        .map_err(map_error)?;
    Ok(Json(ProvisionRouterAccessResponse {
        router_id,
        status: "applied",
    }))
}

async fn provision_vpn(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<ProvisionVpnResponse> {
    let token = bearer(&headers).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                error: "unauthorized".into(),
            }),
        )
    })?;
    let claims = state
        .token_service
        .verify(token, TokenKind::Access)
        .await
        .map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    error: "unauthorized".into(),
                }),
            )
        })?;
    if claims.role != UserRole::Customer && claims.role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                error: "unauthorized".into(),
            }),
        ));
    }
    let peer_config = state
        .use_cases
        .provision_vpn
        .execute(claims.subject.as_str().to_string())
        .await
        .map_err(map_error)?;
    Ok(Json(ProvisionVpnResponse { peer_config }))
}

async fn connect_vpn(
    State(state): State<Arc<AppState>>,
    headers: HeaderMap,
) -> ApiResult<ConnectVpnResponse> {
    let token = bearer(&headers).ok_or_else(|| {
        (
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                error: "unauthorized".into(),
            }),
        )
    })?;
    let claims = state
        .token_service
        .verify(token, TokenKind::Access)
        .await
        .map_err(|_| {
            (
                StatusCode::UNAUTHORIZED,
                Json(ApiError {
                    error: "unauthorized".into(),
                }),
            )
        })?;
    if claims.role != UserRole::Customer && claims.role != UserRole::Admin {
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(ApiError {
                error: "unauthorized".into(),
            }),
        ));
    }
    let result = state
        .use_cases
        .connect_vpn
        .execute(claims.subject.as_str())
        .await
        .map_err(map_error)?;
    Ok(Json(ConnectVpnResponse {
        subscription_id: result.subscription_id,
        exit_router_id: result.exit_router_id,
        exit_router_name: result.exit_router_name,
        exit_router_site: result.exit_router_site,
        remaining_bytes: result.remaining_bytes,
        expires_at: result.expires_at,
        wireguard_config: result.wireguard_config,
    }))
}

fn router_view_response(r: crate::domain::edge::RouterView) -> RouterResponse {
    RouterResponse {
        router_id: r.router_id,
        status: r.status,
        seen_at: r.seen_at,
        max_peers: r.max_peers,
        active_peers: r.active_peers,
        bandwidth_mbps: r.bandwidth_mbps,
        wan_up: r.wan_up,
        tunnel_up: r.tunnel_up,
        cpu_percent: r.cpu_percent,
        name: r.name,
        site: r.site,
        model: r.model,
        management_address: r.management_address,
        platform: r.platform,
        latitude: r.latitude,
        longitude: r.longitude,
        notes: r.notes,
        registered_at: r.registered_at,
    }
}

async fn list_routers(State(state): State<Arc<AppState>>) -> ApiResult<Vec<RouterResponse>> {
    let routers = state
        .use_cases
        .list_routers
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        routers.into_iter().map(router_view_response).collect(),
    ))
}

#[derive(serde::Serialize)]
struct PublicNodeResponse {
    router_id: String,
    name: String,
    site: String,
    status: String,
    bandwidth_mbps: u32,
}

async fn list_public_nodes(
    State(state): State<Arc<AppState>>,
) -> ApiResult<Vec<PublicNodeResponse>> {
    let routers = state
        .use_cases
        .list_routers
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        routers
            .into_iter()
            .map(|r| {
                let fallback = r.router_id.clone();
                PublicNodeResponse {
                    router_id: r.router_id,
                    name: r.name.unwrap_or(fallback),
                    site: r.site.unwrap_or_default(),
                    status: r.status,
                    bandwidth_mbps: r.bandwidth_mbps,
                }
            })
            .collect(),
    ))
}

async fn register_router(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterRouterRequest>,
) -> ApiResult<RouterResponse> {
    let view = state
        .use_cases
        .register_router
        .execute(
            crate::application::use_cases::record_heartbeat::RegisterRouterCommand {
                name: req.name,
                site: req.site,
                model: req.model.unwrap_or_default(),
                management_address: req.management_address.unwrap_or_default(),
                platform: req.platform.unwrap_or_default(),
                latitude: req.latitude,
                longitude: req.longitude,
                notes: req.notes.unwrap_or_default(),
                max_peers: req.max_peers.unwrap_or(50),
                bandwidth_mbps: req.bandwidth_mbps.unwrap_or(100),
            },
        )
        .await
        .map_err(map_error)?;
    Ok(Json(router_view_response(view)))
}

async fn generate_router_bootstrap(
    State(state): State<Arc<AppState>>,
    Path(router_id): Path<String>,
) -> ApiResult<RouterBootstrapResponse> {
    let bootstrap = state
        .use_cases
        .generate_router_bootstrap
        .execute(&router_id)
        .await
        .map_err(map_error)?;
    Ok(Json(RouterBootstrapResponse {
        router_id: bootstrap.router_id,
        script: bootstrap.script,
    }))
}

async fn deploy_router_ssh(
    State(state): State<Arc<AppState>>,
    Path(router_id): Path<String>,
    Json(req): Json<DeployRouterSshRequest>,
) -> ApiResult<DeployRouterSshResponse> {
    let generated = state
        .use_cases
        .generate_router_bootstrap
        .execute(&router_id)
        .await
        .map_err(map_error)?;
    let script_body = req
        .script
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(&generated.script)
        .to_string();

    let host = req.host.trim();
    let username = req.username.trim();
    let port = req.port.unwrap_or(22);
    if host.is_empty() || host.chars().any(|c| c.is_whitespace()) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "invalid SSH host".to_string(),
            }),
        ));
    }
    if username.is_empty() || username.chars().any(|c| c.is_whitespace()) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "invalid SSH username".to_string(),
            }),
        ));
    }
    if port == 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "invalid SSH port".to_string(),
            }),
        ));
    }
    let has_key = req
        .private_key
        .as_deref()
        .is_some_and(|k| !k.trim().is_empty());
    let has_password = req.password.as_deref().is_some_and(|p| !p.is_empty());
    if !has_key && !has_password {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(ApiError {
                error: "provide an SSH password or private key".to_string(),
            }),
        ));
    }

    let safe_id: String = generated
        .router_id
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
        .collect();
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!("roamnet-ssh-{safe_id}-{unique}"));
    if let Err(e) = std::fs::create_dir_all(&tmp_dir) {
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError {
                error: format!("failed to prepare SSH temp dir: {e}"),
            }),
        ));
    }

    let rsc_name = format!("{safe_id}.rsc");
    let local_rsc = tmp_dir.join(&rsc_name);
    if let Err(e) = std::fs::write(&local_rsc, script_body.as_bytes()) {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err((
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ApiError {
                error: format!("failed to write script: {e}"),
            }),
        ));
    }

    #[cfg(unix)]
    use std::os::unix::fs::PermissionsExt;

    let key_path = if let Some(key) = req.private_key.as_deref().filter(|k| !k.trim().is_empty()) {
        let kp = tmp_dir.join("id_key");
        let normalized = if key.ends_with('\n') {
            key.to_string()
        } else {
            format!("{key}\n")
        };
        if std::fs::write(&kp, normalized.as_bytes()).is_err() {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError {
                    error: "failed to prepare SSH key".to_string(),
                }),
            ));
        }
        #[cfg(unix)]
        let _ = std::fs::set_permissions(&kp, std::fs::Permissions::from_mode(0o600));
        Some(kp)
    } else {
        None
    };

    let askpass_path = if key_path.is_none() {
        let ap = tmp_dir.join("askpass.sh");
        let askpass_script = "#!/bin/sh\nprintf '%s\\n' \"$ROAMNET_SSH_PASSWORD\"\n";
        if std::fs::write(&ap, askpass_script.as_bytes()).is_err() {
            let _ = std::fs::remove_dir_all(&tmp_dir);
            return Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(ApiError {
                    error: "failed to prepare SSH askpass".to_string(),
                }),
            ));
        }
        #[cfg(unix)]
        let _ = std::fs::set_permissions(&ap, std::fs::Permissions::from_mode(0o700));
        Some(ap)
    } else {
        None
    };

    let target = format!("{username}@{host}");
    let port_str = port.to_string();
    let mut scp_cmd = tokio::process::Command::new("scp");
    scp_cmd
        .arg("-P")
        .arg(&port_str)
        .arg("-o")
        .arg("StrictHostKeyChecking=accept-new")
        .arg("-o")
        .arg("ConnectTimeout=8");
    if let Some(kp) = key_path.as_ref() {
        scp_cmd.arg("-i").arg(kp).arg("-o").arg("BatchMode=yes");
    } else if let Some(ap) = askpass_path.as_ref() {
        scp_cmd
            .env("SSH_ASKPASS", ap)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env("DISPLAY", ":0")
            .env(
                "ROAMNET_SSH_PASSWORD",
                req.password.as_deref().unwrap_or_default(),
            );
    }
    scp_cmd.arg(&local_rsc).arg(format!("{target}:{rsc_name}"));

    let scp_out = scp_cmd.output().await;
    let scp_ok = match scp_out {
        Ok(out) if out.status.success() => Ok(()),
        Ok(out) => Err(String::from_utf8_lossy(&out.stderr).trim().to_string()),
        Err(e) => Err(e.to_string()),
    };
    if let Err(msg) = scp_ok {
        let _ = std::fs::remove_dir_all(&tmp_dir);
        return Err((
            StatusCode::BAD_GATEWAY,
            Json(ApiError {
                error: if msg.is_empty() {
                    format!("SCP upload to {host}:{port} failed")
                } else {
                    msg
                },
            }),
        ));
    }

    let mut ssh_cmd = tokio::process::Command::new("ssh");
    ssh_cmd
        .arg("-p")
        .arg(&port_str)
        .arg("-o")
        .arg("StrictHostKeyChecking=accept-new")
        .arg("-o")
        .arg("ConnectTimeout=8");
    if let Some(kp) = key_path.as_ref() {
        ssh_cmd.arg("-i").arg(kp).arg("-o").arg("BatchMode=yes");
    } else if let Some(ap) = askpass_path.as_ref() {
        ssh_cmd
            .env("SSH_ASKPASS", ap)
            .env("SSH_ASKPASS_REQUIRE", "force")
            .env("DISPLAY", ":0")
            .env(
                "ROAMNET_SSH_PASSWORD",
                req.password.as_deref().unwrap_or_default(),
            );
    }
    ssh_cmd.arg(&target).arg(format!("/import {rsc_name}"));

    let ssh_out = ssh_cmd.output().await;
    let _ = std::fs::remove_dir_all(&tmp_dir);

    match ssh_out {
        Ok(out) if out.status.success() => Ok(Json(DeployRouterSshResponse {
            router_id: generated.router_id,
            status: "deployed",
            output: String::from_utf8_lossy(&out.stdout).trim().to_string(),
        })),
        Ok(out) => {
            let err_msg = String::from_utf8_lossy(&out.stderr).trim().to_string();
            Err((
                StatusCode::BAD_GATEWAY,
                Json(ApiError {
                    error: if err_msg.is_empty() {
                        format!("SSH /import failed on {host}:{port}")
                    } else {
                        err_msg
                    },
                }),
            ))
        }
        Err(e) => Err((
            StatusCode::BAD_GATEWAY,
            Json(ApiError {
                error: e.to_string(),
            }),
        )),
    }
}

async fn list_sessions(
    State(state): State<Arc<AppState>>,
    Query(query): Query<ListSessionsRequest>,
) -> ApiResult<SessionPageResponse> {
    let page = state
        .use_cases
        .list_sessions
        .execute(ListSessionsQuery {
            page: query.page,
            page_size: query.page_size,
            status: query.status,
        })
        .await
        .map_err(map_error)?;
    let items = page
        .items()
        .iter()
        .map(|session| SessionResponse {
            id: session.id().as_str().to_string(),
            username: session.username().to_string(),
            status: session.status().as_str().to_string(),
            nas_ip_address: session.nas_ip_address().map(str::to_string),
            framed_ip_address: session.framed_ip_address().map(str::to_string),
            started_at: session.started_at(),
            stopped_at: session.stopped_at(),
            usage: UsageCountersResponse {
                input_bytes: session.counters().input_bytes(),
                output_bytes: session.counters().output_bytes(),
                total_bytes: session.counters().total_bytes(),
            },
        })
        .collect();
    Ok(Json(SessionPageResponse {
        items,
        page: page.page(),
        page_size: page.page_size(),
        total_items: page.total_items(),
        total_pages: page.total_pages(),
    }))
}

async fn disconnect_session(
    State(state): State<Arc<AppState>>,
    Path(session_id): Path<String>,
) -> Result<(StatusCode, Json<DisconnectSessionResponse>), (StatusCode, Json<ApiError>)> {
    let receipt = state
        .use_cases
        .disconnect_session
        .execute(&session_id)
        .await
        .map_err(map_error)?;
    Ok((
        StatusCode::ACCEPTED,
        Json(DisconnectSessionResponse {
            session_id: receipt.session_id().as_str().to_string(),
            status: "disconnect_requested",
            requested_at: receipt.requested_at(),
        }),
    ))
}

fn error_response(status: StatusCode, message: &'static str) -> Response<Body> {
    let mut response = (
        status,
        Json(ApiError {
            error: message.to_string(),
        }),
    )
        .into_response();
    apply_security_headers(&mut response);
    response
}

fn apply_security_headers(response: &mut Response<Body>) {
    response.headers_mut().insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
        .headers_mut()
        .insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
}

fn normalize_framework_error(response: Response<Body>) -> Response<Body> {
    let status = response.status();
    if !(status.is_client_error() || status.is_server_error()) {
        return response;
    }
    let is_json = response
        .headers()
        .get(header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|value| value.starts_with("application/json"));
    if is_json {
        return response;
    }
    let message = match status {
        StatusCode::NOT_FOUND => "not found",
        StatusCode::METHOD_NOT_ALLOWED => "method not allowed",
        StatusCode::PAYLOAD_TOO_LARGE => "request body too large",
        StatusCode::UNSUPPORTED_MEDIA_TYPE => "unsupported media type",
        StatusCode::REQUEST_TIMEOUT | StatusCode::GATEWAY_TIMEOUT => "request timed out",
        StatusCode::TOO_MANY_REQUESTS => "rate limit exceeded",
        code if code.is_server_error() => "internal server error",
        _ => "invalid request",
    };
    error_response(status, message)
}

fn constant_time_equal(left: &str, right: &str) -> bool {
    let left = left.as_bytes();
    let right = right.as_bytes();
    let mut difference = left.len() ^ right.len();
    for index in 0..left.len().max(right.len()) {
        difference |= usize::from(*left.get(index).unwrap_or(&0) ^ *right.get(index).unwrap_or(&0));
    }
    difference == 0
}

fn bearer(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

async fn authorized(
    state: &AppState,
    path: String,
    method: Method,
    api_key: Option<String>,
    token: Option<String>,
) -> bool {
    if path == "/agent/heartbeat" && method == Method::POST {
        return constant_time_equal(&state.agent_api_key, api_key.as_deref().unwrap_or_default());
    }
    if (path == "/vpn" || path == "/vpn/connect" || path == "/subscriptions/purchase")
        && method == Method::POST
    {
        let Some(token) = token else {
            return false;
        };
        return state
            .token_service
            .verify(&token, TokenKind::Access)
            .await
            .is_ok_and(|claims| {
                claims.role == UserRole::Customer || claims.role == UserRole::Admin
            });
    }

    let required_role = match (path.as_str(), &method) {
        ("/sessions", &Method::GET)
        | ("/users", &Method::GET)
        | ("/plans", &Method::POST)
        | ("/payments", &Method::GET)
        | ("/payments", &Method::POST)
        | ("/network-access", &Method::POST)
        | ("/routers", &Method::GET)
        | ("/routers", &Method::POST) => Some(UserRole::Admin),
        _ if path.starts_with("/plans/") && (method == Method::PUT || method == Method::DELETE) => {
            Some(UserRole::Admin)
        }
        _ if path.starts_with("/users/") && method == Method::GET => Some(UserRole::Admin),
        _ if path.starts_with("/routers/")
            && path.ends_with("/provision")
            && method == Method::POST =>
        {
            Some(UserRole::Admin)
        }
        _ if path.starts_with("/routers/")
            && path.ends_with("/bootstrap")
            && method == Method::GET =>
        {
            Some(UserRole::Admin)
        }
        _ if path.starts_with("/routers/")
            && path.ends_with("/deploy-ssh")
            && method == Method::POST =>
        {
            Some(UserRole::Admin)
        }
        _ if path.starts_with("/sessions/")
            && path.ends_with("/disconnect")
            && method == Method::POST =>
        {
            Some(UserRole::Admin)
        }
        _ => None,
    };
    let Some(required_role) = required_role else {
        return true;
    };
    let Some(token) = token else {
        return false;
    };
    state
        .token_service
        .verify(&token, TokenKind::Access)
        .await
        .is_ok_and(|claims| claims.role == required_role)
}

async fn guarded_request(
    State(guard): State<GuardState>,
    mut req: Request<Body>,
    next: Next,
) -> Response<Body> {
    let origin = req
        .headers()
        .get(header::ORIGIN)
        .and_then(|value| value.to_str().ok())
        .map(ToOwned::to_owned);
    if let Some(origin) = origin.as_deref() {
        let allowed = if guard.app.cors_origins.is_empty() {
            is_local_dev_origin(origin)
        } else {
            guard.app.cors_origins.iter().any(|a| a == origin)
        };
        if !allowed {
            return error_response(StatusCode::FORBIDDEN, "origin not allowed");
        }
    }

    let client = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|ConnectInfo(addr)| addr.ip().to_string())
        .unwrap_or_else(|| "unknown-client".to_string());
    let now = Instant::now();
    {
        let mut windows = guard.rate_windows.lock().unwrap_or_else(|e| e.into_inner());
        windows
            .retain(|_, window| now.duration_since(window.started_at) < Duration::from_secs(120));
        let window = windows.entry(client).or_insert(RateWindow {
            started_at: now,
            requests: 0,
        });
        if now.duration_since(window.started_at) >= Duration::from_secs(60) {
            window.started_at = now;
            window.requests = 0;
        }
        if window.requests >= guard.app.rate_limit_per_minute {
            let mut response = error_response(StatusCode::TOO_MANY_REQUESTS, "rate limit exceeded");
            add_cors_headers(&mut response, origin.as_deref());
            return response;
        }
        window.requests += 1;
    }

    let path = req.uri().path().to_owned();
    let method = req.method().clone();
    let api_key = req
        .headers()
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .map(str::to_owned);
    if !authorized(&guard.app, path, method, api_key, token).await {
        let mut response = error_response(StatusCode::UNAUTHORIZED, "unauthorized");
        add_cors_headers(&mut response, origin.as_deref());
        return response;
    }

    if req.method() == Method::OPTIONS {
        let mut response = Response::new(Body::empty());
        *response.status_mut() = StatusCode::NO_CONTENT;
        add_cors_headers(&mut response, origin.as_deref());
        return response;
    }

    let max_body_bytes = guard.app.max_body_bytes;
    let timeout = Duration::from_secs(guard.app.request_timeout_secs);
    let response = tokio::time::timeout(timeout, async {
        let body = std::mem::replace(req.body_mut(), Body::empty());
        let body = match to_bytes(body, max_body_bytes).await {
            Ok(body) => body,
            Err(_) => {
                return error_response(StatusCode::PAYLOAD_TOO_LARGE, "request body too large");
            }
        };
        *req.body_mut() = Body::from(body);
        next.run(req).await
    })
    .await
    .unwrap_or_else(|_| error_response(StatusCode::GATEWAY_TIMEOUT, "request timed out"));

    let mut response = normalize_framework_error(response);
    add_cors_headers(&mut response, origin.as_deref());
    response
}

fn is_local_dev_origin(origin: &str) -> bool {
    let Ok(uri) = origin.parse::<axum::http::Uri>() else {
        return false;
    };
    let Some(scheme) = uri.scheme_str() else {
        return false;
    };
    if scheme != "http" && scheme != "https" {
        return false;
    }
    let Some(host) = uri.host() else {
        return false;
    };
    matches!(host, "localhost" | "127.0.0.1" | "::1" | "[::1]")
}

fn add_cors_headers(response: &mut Response<Body>, origin: Option<&str>) {
    apply_security_headers(response);
    if let Some(origin) = origin {
        if let Ok(value) = HeaderValue::from_str(origin) {
            response
                .headers_mut()
                .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, value);
            response
                .headers_mut()
                .insert(header::VARY, HeaderValue::from_static("Origin"));
            response.headers_mut().insert(
                header::ACCESS_CONTROL_ALLOW_METHODS,
                HeaderValue::from_static("GET, POST, PUT, DELETE, OPTIONS"),
            );
            response.headers_mut().insert(
                header::ACCESS_CONTROL_ALLOW_HEADERS,
                HeaderValue::from_static("authorization, content-type, x-api-key"),
            );
        }
    }
}

async fn not_found() -> (StatusCode, Json<ApiError>) {
    (
        StatusCode::NOT_FOUND,
        Json(ApiError {
            error: "not found".into(),
        }),
    )
}

pub fn build_router(state: Arc<AppState>) -> Router {
    let guard = GuardState {
        app: state.clone(),
        rate_windows: Arc::new(Mutex::new(HashMap::new())),
    };
    Router::new()
        .route("/health", get(health))
        .route("/ready", get(readiness))
        .route("/users", post(register_user).get(list_users))
        .route("/users/{user_id}", get(get_customer_details))
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh_tokens))
        .route("/plans", get(list_plans).post(create_plan))
        .route(
            "/plans/{plan_id}",
            axum::routing::put(update_plan).delete(delete_plan),
        )
        .route("/subscriptions/purchase", post(purchase_subscription))
        .route("/sandbox/momo/charge", post(sandbox_momo_charge))
        .route("/payments", get(list_payments).post(record_payment))
        .route("/network-access", post(provision_network_access))
        .route("/vpn", post(provision_vpn))
        .route("/vpn/connect", post(connect_vpn))
        .route("/agent/heartbeat", post(agent_heartbeat))
        .route("/nodes", get(list_public_nodes))
        .route("/routers", get(list_routers).post(register_router))
        .route(
            "/routers/{router_id}/bootstrap",
            get(generate_router_bootstrap),
        )
        .route("/routers/{router_id}/deploy-ssh", post(deploy_router_ssh))
        .route(
            "/routers/{router_id}/provision",
            post(provision_router_access),
        )
        .route("/sessions", get(list_sessions))
        .route(
            "/sessions/{session_id}/disconnect",
            post(disconnect_session),
        )
        .fallback(not_found)
        .with_state(state)
        .layer(middleware::from_fn_with_state(guard, guarded_request))
}
