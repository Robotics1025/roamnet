//! DTOs own serialisation. Domain types never derive serde traits.

use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct RegisterUserRequest {
    pub email: String,
    pub display_name: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshTokenRequest {
    pub refresh_token: String,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub refresh_token: String,
    pub token_type: &'static str,
    pub expires_in: u64,
}

#[derive(Debug, Serialize)]
pub struct UserResponse {
    pub id: String,
    pub email: String,
    pub display_name: String,
}

#[derive(Debug, Serialize)]
pub struct RegisteredUserResponse {
    pub id: String,
}

#[derive(Debug, Serialize)]
pub struct PlanResponse {
    pub id: String,
    pub name: String,
    pub price_cents: u64,
    pub active: bool,
}

#[derive(Debug, Serialize)]
pub struct VoucherResponse {
    pub code: String,
    pub plan_id: String,
    pub redeemed_by: Option<String>,
    pub expires_at: Option<u64>,
}

#[derive(Debug, Deserialize)]
pub struct RedeemVoucherRequest {
    pub user_id: String,
    pub code: String,
}

#[derive(Debug, Serialize)]
pub struct RedeemVoucherResponse {
    pub subscription_id: String,
}

#[derive(Debug, Deserialize)]
pub struct RecordPaymentRequest {
    pub user_id: String,
    pub amount_cents: u64,
    pub currency: String,
    pub reference: String,
}

#[derive(Debug, Serialize)]
pub struct RecordPaymentResponse {
    pub payment_id: String,
}

#[derive(Debug, Deserialize)]
pub struct AgentHeartbeatRequest {
    pub router_id: String,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct RouterHeartbeatResponse {
    pub router_id: String,
    pub status: String,
    pub seen_at: u64,
}

#[derive(Debug, Deserialize)]
pub struct ListSessionsRequest {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub status: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct UsageCountersResponse {
    pub input_bytes: u64,
    pub output_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Serialize)]
pub struct SessionResponse {
    pub id: String,
    pub username: String,
    pub status: String,
    pub nas_ip_address: Option<String>,
    pub framed_ip_address: Option<String>,
    pub started_at: u64,
    pub stopped_at: Option<u64>,
    pub usage: UsageCountersResponse,
}

#[derive(Debug, Serialize)]
pub struct SessionPageResponse {
    pub items: Vec<SessionResponse>,
    pub page: u32,
    pub page_size: u32,
    pub total_items: u64,
    pub total_pages: u64,
}

#[derive(Debug, Serialize)]
pub struct DisconnectSessionResponse {
    pub session_id: String,
    pub status: &'static str,
    pub requested_at: u64,
}

#[derive(Debug, Serialize)]
pub struct ApiError {
    pub error: String,
}

#[derive(Debug, Serialize)]
pub struct HealthResponse {
    pub status: &'static str,
    pub service: &'static str,
}
