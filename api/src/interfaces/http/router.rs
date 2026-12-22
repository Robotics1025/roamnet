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

use crate::application::ports::UseCases;
use crate::application::use_cases::authenticate::AuthenticateCommand;
use crate::application::use_cases::list_sessions::ListSessionsQuery;
use crate::application::use_cases::record_heartbeat::RecordHeartbeatCommand;
use crate::application::use_cases::record_payment::RecordPaymentCommand;
use crate::application::use_cases::redeem_voucher::RedeemVoucherCommand;
use crate::application::use_cases::register_user::RegisterUserCommand;
use crate::domain::auth::TokenKind;
use crate::domain::error::DomainError;
use crate::domain::user::UserRole;
use crate::interfaces::http::dto::{
    AgentHeartbeatRequest, ApiError, DisconnectSessionResponse, HealthResponse,
    ListSessionsRequest, LoginRequest, PlanResponse, RecordPaymentRequest, RecordPaymentResponse,
    RedeemVoucherRequest, RedeemVoucherResponse, RefreshTokenRequest, RegisterUserRequest,
    RegisteredUserResponse, RouterHeartbeatResponse, SessionPageResponse, SessionResponse,
    TokenResponse, UsageCountersResponse, UserResponse, VoucherResponse,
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
        | DomainError::InvalidVoucherCode(_)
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
        | DomainError::VoucherAlreadyRedeemed(_)
        | DomainError::AlreadyProvisioned(_)
        | DomainError::SessionNotActive(_) => StatusCode::CONFLICT,
        DomainError::VoucherExpired(_) => StatusCode::GONE,
        DomainError::UserNotFound(_)
        | DomainError::PlanNotFound(_)
        | DomainError::VoucherNotFound(_)
        | DomainError::SessionNotFound(_) => StatusCode::NOT_FOUND,
        DomainError::DisconnectFailed(_) => StatusCode::BAD_GATEWAY,
        DomainError::Persistence(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    let message = match status {
        StatusCode::INTERNAL_SERVER_ERROR => "internal server error".to_string(),
        StatusCode::UNAUTHORIZED => "unauthorized".to_string(),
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
                id: u.id().as_str().to_string(),
                email: u.email().as_str().to_string(),
                display_name: u.display_name().to_string(),
            })
            .collect(),
    ))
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
                active: p.is_active(),
            })
            .collect(),
    ))
}

async fn list_vouchers(State(state): State<Arc<AppState>>) -> ApiResult<Vec<VoucherResponse>> {
    let vouchers = state
        .use_cases
        .list_vouchers
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        vouchers
            .into_iter()
            .map(|v| VoucherResponse {
                code: v.code().as_str().to_string(),
                plan_id: v.plan_id().as_str().to_string(),
                redeemed_by: v.redeemed_by().map(str::to_string),
                expires_at: v.expires_at(),
            })
            .collect(),
    ))
}

async fn redeem_voucher(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RedeemVoucherRequest>,
) -> ApiResult<RedeemVoucherResponse> {
    let subscription_id = state
        .use_cases
        .redeem_voucher
        .execute(RedeemVoucherCommand {
            user_id: req.user_id,
            code: req.code,
        })
        .await
        .map_err(map_error)?;
    Ok(Json(RedeemVoucherResponse {
        subscription_id: subscription_id.as_str().to_string(),
    }))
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
        })
        .await
        .map_err(map_error)?;
    Ok(Json(RouterHeartbeatResponse {
        router_id: heartbeat.router_id().as_str().to_string(),
        status: heartbeat.status().as_str().to_string(),
        seen_at: heartbeat.seen_at(),
    }))
}

async fn list_routers(
    State(state): State<Arc<AppState>>,
) -> ApiResult<Vec<RouterHeartbeatResponse>> {
    let routers = state
        .use_cases
        .list_routers
        .execute()
        .await
        .map_err(map_error)?;
    Ok(Json(
        routers
            .into_iter()
            .map(|r| RouterHeartbeatResponse {
                router_id: r.router_id().as_str().to_string(),
                status: r.status().as_str().to_string(),
                seen_at: r.seen_at(),
            })
            .collect(),
    ))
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

async fn authorized(state: &AppState, path: String, method: Method, api_key: Option<String>, token: Option<String>) -> bool {
    if path == "/agent/heartbeat" && method == Method::POST {
        return constant_time_equal(&state.agent_api_key, api_key.as_deref().unwrap_or_default());
    }

    let required_role = match (path.as_str(), &method) {
        ("/sessions", &Method::GET)
        | ("/users", &Method::GET)
        | ("/vouchers", &Method::GET)
        | ("/payments", &Method::POST)
        | ("/routers", &Method::GET) => Some(UserRole::Admin),
        ("/vouchers/redeem", &Method::POST) => Some(UserRole::Customer),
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
        if !guard
            .app
            .cors_origins
            .iter()
            .any(|allowed| allowed == origin)
        {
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
    let api_key = req.headers().get("x-api-key").and_then(|value| value.to_str().ok()).map(str::to_owned);
    let token = req.headers().get(header::AUTHORIZATION).and_then(|value| value.to_str().ok()).and_then(|value| value.strip_prefix("Bearer ")).map(str::to_owned);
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
                HeaderValue::from_static("GET, POST, OPTIONS"),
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
        .route("/auth/login", post(login))
        .route("/auth/refresh", post(refresh_tokens))
        .route("/plans", get(list_plans))
        .route("/vouchers", get(list_vouchers))
        .route("/vouchers/redeem", post(redeem_voucher))
        .route("/payments", post(record_payment))
        .route("/agent/heartbeat", post(agent_heartbeat))
        .route("/routers", get(list_routers))
        .route("/sessions", get(list_sessions))
        .route(
            "/sessions/{session_id}/disconnect",
            post(disconnect_session),
        )
        .fallback(not_found)
        .with_state(state)
        .layer(middleware::from_fn_with_state(guard, guarded_request))
}
