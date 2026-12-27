//! Applies WireGuard peers to a MikroTik RouterOS device over its REST API.
//! Used by the lab and by deployments where the WireGuard server terminates on
//! the router rather than on the API host.

use std::net::Ipv4Addr;
use std::time::Duration;

use reqwest::Client;
use serde_json::{Value, json};

use crate::infrastructure::adapters::wireguard::WireGuardControl;

pub struct RouterOsWireGuardControl {
    client: Client,
    base_url: String,
    username: String,
    password: String,
}

impl RouterOsWireGuardControl {
    pub fn from_env() -> Result<Option<Self>, String> {
        let Ok(base_url) = std::env::var("ROAMNET_WG_ROUTEROS_URL") else {
            return Ok(None);
        };
        let base_url = base_url.trim().trim_end_matches('/').to_owned();
        if !(base_url.starts_with("https://") || base_url.starts_with("http://localhost"))
            || base_url.chars().any(char::is_whitespace)
        {
            return Err(
                "ROAMNET_WG_ROUTEROS_URL must be an HTTPS URL (or http://localhost)".to_string(),
            );
        }
        let username = std::env::var("ROAMNET_WG_ROUTEROS_USER")
            .map_err(|_| "ROAMNET_WG_ROUTEROS_USER is required".to_string())?;
        let password = match std::env::var("ROAMNET_WG_ROUTEROS_PASSWORD_FILE") {
            Ok(path) => std::fs::read_to_string(path)
                .map_err(|_| "cannot read ROAMNET_WG_ROUTEROS_PASSWORD_FILE".to_string())?
                .trim_end_matches(['\r', '\n'])
                .to_owned(),
            Err(_) => std::env::var("ROAMNET_WG_ROUTEROS_PASSWORD")
                .map_err(|_| "ROAMNET_WG_ROUTEROS_PASSWORD is required".to_string())?,
        };
        if username.is_empty() || password.is_empty() {
            return Err("ROAMNET_WG_ROUTEROS_USER/PASSWORD must not be empty".into());
        }
        let insecure = std::env::var("ROAMNET_WG_ROUTEROS_INSECURE")
            .is_ok_and(|value| value.eq_ignore_ascii_case("true"));
        Self::new(base_url, username, password, insecure).map(Some)
    }

    pub fn new(
        base_url: String,
        username: String,
        password: String,
        insecure_tls: bool,
    ) -> Result<Self, String> {
        let client = Client::builder()
            .timeout(Duration::from_secs(6))
            .danger_accept_invalid_certs(insecure_tls)
            .build()
            .map_err(|error| format!("invalid RouterOS HTTP client: {error}"))?;
        Ok(Self {
            client,
            base_url,
            username,
            password,
        })
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn peer_payload(interface: &str, public_key: &str, allowed_ip: Ipv4Addr) -> Value {
        json!({
            "interface": interface,
            "public-key": public_key,
            "allowed-address": format!("{allowed_ip}/32"),
            "comment": "roamnet-api"
        })
    }
}

#[async_trait::async_trait]
impl WireGuardControl for RouterOsWireGuardControl {
    async fn add_peer(
        &self,
        interface: &str,
        public_key: &str,
        allowed_ip: Ipv4Addr,
    ) -> Result<(), String> {
        let response = self
            .client
            .post(self.url("/rest/interface/wireguard/peers"))
            .basic_auth(&self.username, Some(&self.password))
            .json(&Self::peer_payload(interface, public_key, allowed_ip))
            .send()
            .await
            .map_err(|error| format!("RouterOS peer add failed: {error}"))?;
        let status = response.status();
        if status.is_success() || status.as_u16() == 409 {
            // 409 means this public key / allowed address is already present.
            return Ok(());
        }
        Err(format!(
            "RouterOS peer add returned {status}: {}",
            response.text().await.unwrap_or_default()
        ))
    }

    async fn remove_peer(&self, interface: &str, public_key: &str) -> Result<(), String> {
        let url = self.url("/rest/interface/wireguard/peers");
        let response = self
            .client
            .get(url)
            .query(&[("public-key", public_key), ("interface", interface)])
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await
            .map_err(|error| format!("RouterOS peer lookup failed: {error}"))?;
        if !response.status().is_success() {
            return Err(format!(
                "RouterOS peer lookup returned {}",
                response.status()
            ));
        }
        let peers: Value = response
            .json()
            .await
            .map_err(|error| format!("invalid RouterOS peer response: {error}"))?;
        let Some(peers) = peers.as_array() else {
            return Ok(());
        };
        for peer in peers {
            let Some(id) = peer.get(".id").and_then(Value::as_str) else {
                continue;
            };
            let delete = self
                .client
                .delete(self.url(&format!("/rest/interface/wireguard/peers/{id}")))
                .basic_auth(&self.username, Some(&self.password))
                .send()
                .await
                .map_err(|error| format!("RouterOS peer delete failed: {error}"))?;
            if !delete.status().is_success() {
                return Err(format!("RouterOS peer delete returned {}", delete.status()));
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn peer_payload_matches_routeros_rest_schema() {
        let payload = RouterOsWireGuardControl::peer_payload(
            "wg-roamnet",
            "test-public-key",
            "10.99.4.2".parse().unwrap(),
        );
        assert_eq!(payload["interface"], "wg-roamnet");
        assert_eq!(payload["public-key"], "test-public-key");
        assert_eq!(payload["allowed-address"], "10.99.4.2/32");
        assert_eq!(payload["comment"], "roamnet-api");
    }
}
