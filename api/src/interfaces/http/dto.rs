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
    pub role: &'static str,
    pub status: &'static str,
    pub active_plan: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct CustomerSubscriptionResponse {
    pub subscription_id: String,
    pub plan_id: String,
    pub plan_name: Option<String>,
    pub duration_seconds: Option<u64>,
    pub expires_at: u64,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct CustomerDetailResponse {
    pub id: String,
    pub email: String,
    pub display_name: String,
    pub role: &'static str,
    pub active_subscription: Option<CustomerSubscriptionResponse>,
    pub payments: Vec<PaymentResponse>,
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
    pub currency: String,
    pub data_limit_bytes: u64,
    pub duration_seconds: u64,
    pub speed_limit_kbps: u32,
    pub active: bool,
}

#[derive(Debug, Deserialize)]
pub struct CreatePlanRequest {
    pub name: String,
    pub price_cents: u64,
    pub currency: Option<String>,
    pub data_limit_bytes: Option<u64>,
    pub duration_seconds: Option<u64>,
    pub speed_limit_kbps: Option<u32>,
}

#[derive(Debug, Deserialize)]
pub struct UpdatePlanRequest {
    pub name: String,
    pub price_cents: u64,
    pub currency: Option<String>,
    pub data_limit_bytes: Option<u64>,
    pub duration_seconds: Option<u64>,
    pub speed_limit_kbps: Option<u32>,
    pub active: Option<bool>,
}

#[derive(Debug, Deserialize)]
pub struct PurchaseSubscriptionRequest {
    pub user_id: Option<String>,
    pub plan_id: String,
    #[serde(alias = "payment_reference")]
    pub payment_token: String,
}

#[derive(Debug, Deserialize)]
pub struct SandboxMomoChargeRequest {
    pub phone: String,
    pub amount_cents: u64,
    pub currency: String,
}

#[derive(Debug, Serialize)]
pub struct SandboxMomoChargeResponse {
    pub reference: String,
    pub payment_token: String,
}

#[derive(Debug, Serialize)]
pub struct PurchaseSubscriptionResponse {
    pub subscription_id: String,
    pub plan_id: String,
    pub data_limit_bytes: u64,
    pub remaining_bytes: u64,
    pub expires_at: u64,
    pub status: String,
}

#[derive(Debug, Serialize)]
pub struct ConnectVpnResponse {
    pub subscription_id: String,
    pub exit_router_id: String,
    pub exit_router_name: String,
    pub exit_router_site: String,
    pub remaining_bytes: u64,
    pub expires_at: u64,
    pub wireguard_config: String,
}

#[derive(Debug, Serialize)]
pub struct RouterBootstrapResponse {
    pub router_id: String,
    pub script: String,
}

#[derive(Debug, Deserialize)]
pub struct DeployRouterSshRequest {
    pub host: String,
    pub port: Option<u16>,
    pub username: String,
    pub password: Option<String>,
    pub private_key: Option<String>,
    pub script: Option<String>,
}

#[derive(Debug, Serialize)]
pub struct DeployRouterSshResponse {
    pub router_id: String,
    pub status: &'static str,
    pub output: String,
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

#[derive(Debug, Serialize)]
pub struct PaymentResponse {
    pub id: String,
    pub user_id: String,
    pub amount_cents: u64,
    pub currency: String,
    pub reference: String,
    pub status: String,
    pub recorded_at: u64,
}

#[derive(Debug, Deserialize)]
pub struct AgentHeartbeatRequest {
    pub router_id: String,
    pub status: String,
    pub wan_up: Option<bool>,
    pub tunnel_up: Option<bool>,
    pub cpu_percent: Option<u8>,
    pub active_peers: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct RouterHeartbeatResponse {
    pub router_id: String,
    pub status: String,
    pub seen_at: u64,
}

#[derive(Debug, Deserialize)]
pub struct RegisterRouterRequest {
    pub name: String,
    pub site: String,
    pub model: Option<String>,
    pub management_address: Option<String>,
    pub platform: Option<String>,
    pub latitude: Option<f64>,
    pub longitude: Option<f64>,
    pub notes: Option<String>,
    pub max_peers: Option<u32>,
    pub bandwidth_mbps: Option<u32>,
}

#[derive(Debug, Serialize)]
pub struct RouterResponse {
    pub router_id: String,
    pub status: String,
    pub seen_at: u64,
    pub max_peers: u32,
    pub active_peers: u32,
    pub bandwidth_mbps: u32,
    pub wan_up: bool,
    pub tunnel_up: bool,
    pub cpu_percent: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub site: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub management_address: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub platform: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub longitude: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notes: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub registered_at: Option<u64>,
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

#[derive(Debug, Deserialize)]
pub struct ProvisionNetworkAccessRequest {
    pub router_id: String,
    pub user_id: String,
    pub subscription_id: String,
    pub hotspot_username: String,
    pub hotspot_password: String,
    pub hotspot_profile: String,
    pub queue_target: String,
    pub queue_max_limit: String,
}

#[derive(Debug, Deserialize)]
pub struct ProvisionRouterAccessRequest {
    pub user_id: String,
    pub subscription_id: String,
    pub hotspot_username: String,
    pub hotspot_password: String,
    pub hotspot_profile: String,
    pub queue_target: String,
    pub queue_max_limit: String,
}

#[derive(Debug, Serialize)]
pub struct ProvisionNetworkAccessResponse {
    pub subscription_id: String,
    pub peer_config: String,
}

#[derive(Debug, Serialize)]
pub struct ProvisionRouterAccessResponse {
    pub router_id: String,
    pub status: &'static str,
}

#[derive(Debug, Serialize)]
pub struct ProvisionVpnResponse {
    pub peer_config: String,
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
