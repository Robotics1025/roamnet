//! HTTP adapter for dispatching provisioning commands to a site's Go agent.

use std::time::Duration;

use async_trait::async_trait;
use reqwest::Client;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::application::ports::AgentClient;
use crate::domain::error::DomainError;
use crate::domain::user::UserId;

const PROVISION_PATH: &str = "/commands/provision";
const REVOKE_PATH: &str = "/commands/revoke";

#[derive(Clone)]
pub struct HttpAgentClient {
    base_url: String,
    api_key: String,
    client: Client,
}

impl HttpAgentClient {
    pub fn new(
        base_url: impl Into<String>,
        api_key: impl Into<String>,
        timeout: Duration,
    ) -> Result<Self, DomainError> {
        let base_url = base_url.into().trim_end_matches('/').to_string();
        let api_key = api_key.into();
        if base_url.is_empty() || api_key.trim().is_empty() || timeout.is_zero() {
            return Err(DomainError::Persistence(
                "agent URL, API key, and a positive timeout are required".into(),
            ));
        }
        let client = Client::builder()
            .timeout(timeout)
            .build()
            .map_err(|e| DomainError::Persistence(format!("build agent HTTP client: {e}")))?;
        Ok(Self { base_url, api_key, client })
    }

    async fn dispatch<T: Serialize>(&self, path: &str, operation: &str, identity: &str, body: &T) -> Result<(), DomainError> {
        let key = idempotency_key(operation, identity);
        let response = self.client
            .post(format!("{}{path}", self.base_url))
            .header("X-API-Key", &self.api_key)
            .header("Idempotency-Key", key)
            .json(body)
            .send()
            .await
            .map_err(|e| DomainError::Persistence(format!("agent command request failed: {e}")))?;

        if response.status().is_success() {
            return Ok(());
        }
        let status = response.status();
        let detail = response.text().await.unwrap_or_default();
        Err(DomainError::Persistence(format!(
            "agent command returned {}{}",
            status,
            if detail.is_empty() { String::new() } else { format!(": {}", detail.chars().take(256).collect::<String>()) }
        )))
    }
}

#[derive(Serialize)]
struct ProvisionRequest<'a> {
    user_id: &'a str,
    subscription_id: &'a str,
}

#[derive(Serialize)]
struct RevokeRequest<'a> {
    subscription_id: &'a str,
}

fn idempotency_key(operation: &str, identity: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(b"roamnet-agent-command-v1\0");
    hasher.update(operation.as_bytes());
    hasher.update(b"\0");
    hasher.update(identity.as_bytes());
    format!("roamnet-{}", hex_digest(hasher.finalize().as_slice()))
}

fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        output.push(HEX[(byte >> 4) as usize] as char);
        output.push(HEX[(byte & 0x0f) as usize] as char);
    }
    output
}

#[async_trait]
impl AgentClient for HttpAgentClient {
    async fn apply_provisioning(&self, user_id: &UserId, subscription_id: &str) -> Result<(), DomainError> {
        let identity = format!("{}:{subscription_id}", user_id.as_str());
        self.dispatch(
            PROVISION_PATH,
            "provision",
            &identity,
            &ProvisionRequest { user_id: user_id.as_str(), subscription_id },
        ).await
    }

    async fn revoke_provisioning(&self, subscription_id: &str) -> Result<(), DomainError> {
        self.dispatch(
            REVOKE_PATH,
            "revoke",
            subscription_id,
            &RevokeRequest { subscription_id },
        ).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::{extract::State, http::{HeaderMap, StatusCode}, routing::post, Json, Router};
    use serde_json::{json, Value};
    use std::{net::SocketAddr, sync::{Arc, Mutex}};
    use tokio::net::TcpListener;

    #[derive(Clone, Default)]
    struct Capture(Arc<Mutex<Vec<(String, String, Value)>>>);

    async fn capture_request(State(capture): State<Capture>, headers: HeaderMap, Json(body): Json<Value>) -> StatusCode {
        capture.0.lock().unwrap().push((
            headers.get("x-api-key").and_then(|v| v.to_str().ok()).unwrap_or_default().into(),
            headers.get("idempotency-key").and_then(|v| v.to_str().ok()).unwrap_or_default().into(),
            body,
        ));
        StatusCode::NO_CONTENT
    }

    async fn test_server() -> (String, Capture, tokio::task::JoinHandle<()>) {
        let capture = Capture::default();
        let app = Router::new()
            .route(PROVISION_PATH, post(capture_request))
            .route(REVOKE_PATH, post(capture_request))
            .with_state(capture.clone());
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr: SocketAddr = listener.local_addr().unwrap();
        let task = tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
        (format!("http://{addr}"), capture, task)
    }

    #[tokio::test]
    async fn sends_authenticated_idempotent_provision_and_revoke_commands() {
        let (url, capture, server) = test_server().await;
        let client = HttpAgentClient::new(url, "secret", Duration::from_secs(2)).unwrap();
        client.apply_provisioning(&UserId::new("usr-1"), "sub-1").await.unwrap();
        client.revoke_provisioning("sub-1").await.unwrap();
        server.abort();

        let requests = capture.0.lock().unwrap();
        assert_eq!(requests.len(), 2);
        assert_eq!(requests[0].0, "secret");
        assert!(requests[0].1.starts_with("roamnet-"));
        assert_eq!(requests[0].2, json!({"user_id":"usr-1","subscription_id":"sub-1"}));
        assert_eq!(requests[1].0, "secret");
        assert_ne!(requests[0].1, requests[1].1);
        assert_eq!(requests[1].2, json!({"subscription_id":"sub-1"}));
        assert_eq!(
            requests[0].1,
            idempotency_key("provision", "usr-1:sub-1")
        );
    }

    #[test]
    fn rejects_missing_configuration_and_non_positive_timeout() {
        assert!(HttpAgentClient::new("", "secret", Duration::from_secs(1)).is_err());
        assert!(HttpAgentClient::new("http://localhost", " ", Duration::from_secs(1)).is_err());
        assert!(HttpAgentClient::new("http://localhost", "secret", Duration::ZERO).is_err());
    }
}
