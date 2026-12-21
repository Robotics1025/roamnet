use std::sync::Arc;

use axum::extract::State;
use axum::http::StatusCode;
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::application::ports::UseCases;
use crate::domain::error::DomainError;
use crate::interfaces::http::dto::{
    ApiError, HealthResponse, RegisterUserRequest, RegisteredUserResponse, UserResponse,
};

#[derive(Clone)]
pub struct AppState {
    pub use_cases: UseCases,
}

fn map_error(err: DomainError) -> (StatusCode, Json<ApiError>) {
    let status = match err {
        DomainError::InvalidEmail(_)
        | DomainError::InvalidDisplayName
        | DomainError::InvalidPlan
        | DomainError::InvalidVoucherCode(_)
        | DomainError::InvalidSubscription
        | DomainError::PlanInactive(_) | DomainError::AlreadyProvisioned(_) => {
            StatusCode::BAD_REQUEST
        }
        DomainError::UserAlreadyExists(_) | DomainError::VoucherAlreadyRedeemed(_) => {
            StatusCode::CONFLICT
        }
        DomainError::VoucherExpired(_) => StatusCode::GONE,
        DomainError::UserNotFound(_) | DomainError::PlanNotFound(_) | DomainError::VoucherNotFound(_) => {
            StatusCode::NOT_FOUND
        }
        DomainError::Persistence(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(ApiError { error: err.to_string() }))
}

async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok",
        service: "roamnet-api",
    })
}

async fn register_user(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterUserRequest>,
) -> Result<Json<RegisteredUserResponse>, (StatusCode, Json<ApiError>)> {
    let command = crate::application::use_cases::register_user::RegisterUserCommand {
        email: req.email,
        display_name: req.display_name,
    };
    let id = state
        .use_cases
        .register_user
        .execute(command)
        .await
        .map_err(map_error)?;
    Ok(Json(RegisteredUserResponse {
        id: id.as_str().to_string(),
    }))
}

async fn list_users(
    State(state): State<Arc<AppState>>,
) -> Result<Json<Vec<UserResponse>>, (StatusCode, Json<ApiError>)> {
    let users = state.use_cases.list_users.execute().await.map_err(map_error)?;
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

pub fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(health))
        .route("/users", post(register_user).get(list_users))
        .with_state(state)
}
