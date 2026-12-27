//! WireGuard peer adapter. It stores an encrypted client private key and an
//! address lease in PostgreSQL, then applies the peer to a local `wg` interface.
//! `provision` returns an importable client configuration; `deprovision` accepts
//! its `PeerId` comment, the user's ID, or the peer's public key.

use std::net::Ipv4Addr;
use std::process::Command;
use std::sync::Arc;

use aes_gcm::aead::{Aead, KeyInit};
use aes_gcm::{Aes256Gcm, Nonce};
use async_trait::async_trait;
use base64::Engine;
use ipnet::Ipv4Net;
use rand::RngCore;
use sqlx::PgPool;
use x25519_dalek::{PublicKey, StaticSecret};

use crate::application::ports::VpnProvisioner;
use crate::domain::error::DomainError;
use crate::domain::user::UserId;

#[derive(Clone)]
pub struct WireGuardConfig {
    pub interface: String,
    pub server_public_key: String,
    pub endpoint: String,
    pub address_pool: Ipv4Net,
    pub client_dns: Option<String>,
    pub client_allowed_ips: String,
    pub persistent_keepalive_seconds: u16,
    storage_key: [u8; 32],
}

impl WireGuardConfig {
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        interface: impl Into<String>,
        server_public_key: impl Into<String>,
        endpoint: impl Into<String>,
        address_pool: Ipv4Net,
        client_dns: Option<String>,
        client_allowed_ips: impl Into<String>,
        persistent_keepalive_seconds: u16,
        storage_key: [u8; 32],
    ) -> Result<Self, DomainError> {
        let config = Self {
            interface: interface.into(),
            server_public_key: server_public_key.into(),
            endpoint: endpoint.into(),
            address_pool,
            client_dns,
            client_allowed_ips: client_allowed_ips.into(),
            persistent_keepalive_seconds,
            storage_key,
        };
        if config.interface.trim().is_empty()
            || config.server_public_key.trim().is_empty()
            || config.endpoint.trim().is_empty()
            || config.client_allowed_ips.trim().is_empty()
            || config.address_pool.prefix_len() > 30
        {
            return Err(DomainError::Persistence(
                "invalid WireGuard provisioning configuration".into(),
            ));
        }
        Ok(config)
    }

    fn encrypt_private_key(&self, private_key: &[u8]) -> Result<Vec<u8>, DomainError> {
        let cipher = Aes256Gcm::new_from_slice(&self.storage_key)
            .map_err(|_| DomainError::Persistence("invalid WireGuard storage key".into()))?;
        let mut nonce_bytes = [0_u8; 12];
        rand::rngs::OsRng.fill_bytes(&mut nonce_bytes);
        let ciphertext = cipher
            .encrypt(Nonce::from_slice(&nonce_bytes), private_key)
            .map_err(|_| {
                DomainError::Persistence("failed to encrypt WireGuard private key".into())
            })?;
        let mut stored = nonce_bytes.to_vec();
        stored.extend(ciphertext);
        Ok(stored)
    }

    fn decrypt_private_key(&self, stored: &[u8]) -> Result<[u8; 32], DomainError> {
        if stored.len() < 12 {
            return Err(DomainError::Persistence(
                "stored WireGuard private key is malformed".into(),
            ));
        }
        let cipher = Aes256Gcm::new_from_slice(&self.storage_key)
            .map_err(|_| DomainError::Persistence("invalid WireGuard storage key".into()))?;
        let plaintext = cipher
            .decrypt(Nonce::from_slice(&stored[..12]), &stored[12..])
            .map_err(|_| {
                DomainError::Persistence(
                    "could not decrypt WireGuard key; check ROAMNET_WG_STORAGE_KEY".into(),
                )
            })?;
        plaintext.try_into().map_err(|_| {
            DomainError::Persistence("stored WireGuard private key has invalid length".into())
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WireGuardPeer {
    pub user_id: String,
    pub public_key: String,
    pub assigned_address: Ipv4Addr,
    pub encrypted_private_key: Vec<u8>,
}

/// Database seam used by the adapter. The PostgreSQL implementation serializes
/// allocation per user and enforces unique addresses/public keys in the schema.
#[async_trait]
pub trait WireGuardPeerStore: Send + Sync {
    async fn get_or_create(
        &self,
        user_id: &str,
        public_key: &str,
        encrypted_private_key: &[u8],
        pool: Ipv4Net,
    ) -> Result<WireGuardPeer, DomainError>;

    async fn find_by_id(&self, peer_id: &str) -> Result<Option<WireGuardPeer>, DomainError>;
    async fn delete_if_matches(&self, user_id: &str, public_key: &str) -> Result<(), DomainError>;
    async fn delete_peer(&self, user_id: &str, public_key: &str) -> Result<(), DomainError>;
}

#[derive(Clone)]
pub struct PgWireGuardPeerStore {
    pool: PgPool,
}

impl PgWireGuardPeerStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl WireGuardPeerStore for PgWireGuardPeerStore {
    async fn get_or_create(
        &self,
        user_id: &str,
        public_key: &str,
        encrypted_private_key: &[u8],
        address_pool: Ipv4Net,
    ) -> Result<WireGuardPeer, DomainError> {
        let mut tx = self.pool.begin().await.map_err(persistence_error)?;
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(user_id)
            .execute(&mut *tx)
            .await
            .map_err(persistence_error)?;

        if let Some(peer) = sqlx::query_as::<_, (String, String, String, Vec<u8>)>(
            "SELECT user_id, peer_public_key, host(assigned_address), private_key_ciphertext FROM roamnet_wireguard_peers WHERE user_id = $1 FOR UPDATE",
        )
        .bind(user_id)
        .fetch_optional(&mut *tx)
        .await
        .map_err(persistence_error)?
        {
            tx.commit().await.map_err(persistence_error)?;
            return Ok(WireGuardPeer {
                user_id: peer.0,
                public_key: peer.1,
                assigned_address: peer.2.parse().map_err(persistence_error)?,
                encrypted_private_key: peer.3,
            });
        }

        // Address uniqueness is global to this peer table, not just per user.
        sqlx::query(
            "SELECT pg_advisory_xact_lock(hashtext('roamnet-wireguard-address-allocation'))",
        )
        .execute(&mut *tx)
        .await
        .map_err(persistence_error)?;
        let mut address = None;
        for candidate in address_pool.hosts().skip(1) {
            let is_used: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM roamnet_wireguard_peers WHERE assigned_address = $1::inet)",
            )
            .bind(candidate.to_string())
            .fetch_one(&mut *tx)
            .await
            .map_err(persistence_error)?;
            if !is_used {
                address = Some(candidate);
                break;
            }
        }
        let address = address.ok_or_else(|| {
            DomainError::Persistence(format!(
                "WireGuard address pool {address_pool} is exhausted"
            ))
        })?;

        sqlx::query(
            "INSERT INTO roamnet_wireguard_peers (user_id, peer_public_key, assigned_address, private_key_ciphertext) VALUES ($1, $2, $3::inet, $4)",
        )
        .bind(user_id)
        .bind(public_key)
        .bind(address.to_string())
        .bind(encrypted_private_key)
        .execute(&mut *tx)
        .await
        .map_err(persistence_error)?;
        tx.commit().await.map_err(persistence_error)?;
        Ok(WireGuardPeer {
            user_id: user_id.to_owned(),
            public_key: public_key.to_owned(),
            assigned_address: address,
            encrypted_private_key: encrypted_private_key.to_vec(),
        })
    }

    async fn find_by_id(&self, peer_id: &str) -> Result<Option<WireGuardPeer>, DomainError> {
        let peer_id = normalize_peer_id(peer_id);
        let peer = sqlx::query_as::<_, (String, String, String, Vec<u8>)>(
            "SELECT user_id, peer_public_key, host(assigned_address), private_key_ciphertext FROM roamnet_wireguard_peers WHERE user_id = $1 OR peer_public_key = $1",
        )
        .bind(peer_id)
        .fetch_optional(&self.pool)
        .await
        .map_err(persistence_error)?;
        peer.map(|peer| {
            Ok(WireGuardPeer {
                user_id: peer.0,
                public_key: peer.1,
                assigned_address: peer.2.parse().map_err(persistence_error)?,
                encrypted_private_key: peer.3,
            })
        })
        .transpose()
    }

    async fn delete_if_matches(&self, user_id: &str, public_key: &str) -> Result<(), DomainError> {
        sqlx::query(
            "DELETE FROM roamnet_wireguard_peers WHERE user_id = $1 AND peer_public_key = $2",
        )
        .bind(user_id)
        .bind(public_key)
        .execute(&self.pool)
        .await
        .map_err(persistence_error)?;
        Ok(())
    }

    async fn delete_peer(&self, user_id: &str, public_key: &str) -> Result<(), DomainError> {
        self.delete_if_matches(user_id, public_key).await
    }
}

/// Minimal command boundary; tests can verify exact peer changes without
/// requiring root privileges or an installed WireGuard interface.
#[async_trait]
pub trait WireGuardControl: Send + Sync {
    async fn add_peer(
        &self,
        interface: &str,
        public_key: &str,
        allowed_ip: Ipv4Addr,
    ) -> Result<(), String>;
    async fn remove_peer(&self, interface: &str, public_key: &str) -> Result<(), String>;
}

pub struct SystemWireGuardControl;

#[async_trait]
impl WireGuardControl for SystemWireGuardControl {
    async fn add_peer(
        &self,
        interface: &str,
        public_key: &str,
        allowed_ip: Ipv4Addr,
    ) -> Result<(), String> {
        let interface = interface.to_owned();
        let public_key = public_key.to_owned();
        let allowed_ip = format!("{allowed_ip}/32");
        tokio::task::spawn_blocking(move || {
            run_wg(&[
                "set",
                &interface,
                "peer",
                &public_key,
                "allowed-ips",
                &allowed_ip,
            ])
        })
        .await
        .map_err(|error| format!("wg task failed: {error}"))?
    }

    async fn remove_peer(&self, interface: &str, public_key: &str) -> Result<(), String> {
        let interface = interface.to_owned();
        let public_key = public_key.to_owned();
        tokio::task::spawn_blocking(move || {
            run_wg(&["set", &interface, "peer", &public_key, "remove"])
        })
        .await
        .map_err(|error| format!("wg task failed: {error}"))?
    }
}

fn run_wg(args: &[&str]) -> Result<(), String> {
    let output = Command::new("wg")
        .args(args)
        .output()
        .map_err(|error| format!("could not execute wg: {error}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "wg exited with {}: {}",
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

pub struct WireGuardProvisioner {
    config: WireGuardConfig,
    store: Arc<dyn WireGuardPeerStore>,
    control: Arc<dyn WireGuardControl>,
}

impl WireGuardProvisioner {
    pub fn new(
        config: WireGuardConfig,
        store: Arc<dyn WireGuardPeerStore>,
        control: Arc<dyn WireGuardControl>,
    ) -> Self {
        Self {
            config,
            store,
            control,
        }
    }

    pub fn postgres(config: WireGuardConfig, pool: PgPool) -> Self {
        Self::postgres_with_control(config, pool, Arc::new(SystemWireGuardControl))
    }

    pub fn postgres_with_control(
        config: WireGuardConfig,
        pool: PgPool,
        control: Arc<dyn WireGuardControl>,
    ) -> Self {
        Self::new(config, Arc::new(PgWireGuardPeerStore::new(pool)), control)
    }

    fn generate_keypair(&self) -> Result<([u8; 32], String), DomainError> {
        let secret = StaticSecret::random_from_rng(rand::rngs::OsRng);
        let public = PublicKey::from(&secret);
        let public_key = base64::engine::general_purpose::STANDARD.encode(public.as_bytes());
        Ok((*secret.as_bytes(), public_key))
    }

    fn client_config(&self, peer: &WireGuardPeer) -> Result<String, DomainError> {
        let private_key = self
            .config
            .decrypt_private_key(&peer.encrypted_private_key)?;
        let private_key = base64::engine::general_purpose::STANDARD.encode(private_key);
        let mut config = format!(
            "# PeerId = {}\n[Interface]\nPrivateKey = {}\nAddress = {}/32\n",
            peer.user_id, private_key, peer.assigned_address
        );
        if let Some(dns) = self
            .config
            .client_dns
            .as_deref()
            .filter(|dns| !dns.trim().is_empty())
        {
            config.push_str(&format!("DNS = {}\n", dns.trim()));
        }
        config.push_str(&format!(
            "\n[Peer]\nPublicKey = {}\nEndpoint = {}\nAllowedIPs = {}\n",
            self.config.server_public_key, self.config.endpoint, self.config.client_allowed_ips
        ));
        if self.config.persistent_keepalive_seconds > 0 {
            config.push_str(&format!(
                "PersistentKeepalive = {}\n",
                self.config.persistent_keepalive_seconds
            ));
        }
        Ok(config)
    }
}

#[async_trait]
impl VpnProvisioner for WireGuardProvisioner {
    async fn provision(&self, user_id: &UserId) -> Result<String, DomainError> {
        let (private_key, public_key) = self.generate_keypair()?;
        let encrypted_private_key = self.config.encrypt_private_key(&private_key)?;
        let peer = self
            .store
            .get_or_create(
                user_id.as_str(),
                &public_key,
                &encrypted_private_key,
                self.config.address_pool,
            )
            .await?;

        // Re-applying an existing peer makes a retry repair runtime state after
        // an interface restart, while preserving the original address/key pair.
        if let Err(error) = self
            .control
            .add_peer(
                &self.config.interface,
                &peer.public_key,
                peer.assigned_address,
            )
            .await
        {
            // Only remove the row when this call created it. If this was a
            // retry of an existing peer, keep its durable key/address intact.
            if peer.public_key == public_key {
                self.store
                    .delete_if_matches(&peer.user_id, &peer.public_key)
                    .await?;
            }
            return Err(DomainError::Persistence(format!(
                "WireGuard peer apply failed: {error}"
            )));
        }
        self.client_config(&peer)
    }

    async fn deprovision(&self, peer_id: &str) -> Result<(), DomainError> {
        let peer_id = normalize_peer_id(peer_id);
        let Some(peer) = self.store.find_by_id(peer_id).await? else {
            return Ok(());
        };
        self.control
            .remove_peer(&self.config.interface, &peer.public_key)
            .await
            .map_err(|error| {
                DomainError::Persistence(format!("WireGuard peer removal failed: {error}"))
            })?;
        self.store
            .delete_peer(&peer.user_id, &peer.public_key)
            .await
    }
}

fn normalize_peer_id(peer_id: &str) -> &str {
    peer_id
        .lines()
        .find_map(|line| line.trim().strip_prefix("# PeerId = "))
        .unwrap_or(peer_id)
        .trim()
}

fn persistence_error(error: impl std::fmt::Display) -> DomainError {
    DomainError::Persistence(format!("WireGuard SQL operation failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;
    use tokio::sync::Mutex as AsyncMutex;

    #[derive(Default)]
    struct FakeStore {
        peers: AsyncMutex<HashMap<String, WireGuardPeer>>,
    }

    #[async_trait]
    impl WireGuardPeerStore for FakeStore {
        async fn get_or_create(
            &self,
            user_id: &str,
            public_key: &str,
            encrypted_private_key: &[u8],
            pool: Ipv4Net,
        ) -> Result<WireGuardPeer, DomainError> {
            let mut peers = self.peers.lock().await;
            if let Some(peer) = peers.get(user_id) {
                return Ok(peer.clone());
            }
            let used: std::collections::HashSet<_> =
                peers.values().map(|peer| peer.assigned_address).collect();
            let address = pool
                .hosts()
                .skip(1)
                .find(|address| !used.contains(address))
                .ok_or_else(|| DomainError::Persistence("test pool exhausted".into()))?;
            let peer = WireGuardPeer {
                user_id: user_id.into(),
                public_key: public_key.into(),
                assigned_address: address,
                encrypted_private_key: encrypted_private_key.to_vec(),
            };
            peers.insert(user_id.into(), peer.clone());
            Ok(peer)
        }

        async fn find_by_id(&self, peer_id: &str) -> Result<Option<WireGuardPeer>, DomainError> {
            Ok(self
                .peers
                .lock()
                .await
                .values()
                .find(|peer| peer.user_id == peer_id || peer.public_key == peer_id)
                .cloned())
        }

        async fn delete_if_matches(
            &self,
            user_id: &str,
            public_key: &str,
        ) -> Result<(), DomainError> {
            let mut peers = self.peers.lock().await;
            if peers
                .get(user_id)
                .is_some_and(|peer| peer.public_key == public_key)
            {
                peers.remove(user_id);
            }
            Ok(())
        }

        async fn delete_peer(&self, user_id: &str, public_key: &str) -> Result<(), DomainError> {
            self.delete_if_matches(user_id, public_key).await
        }
    }

    #[derive(Default)]
    struct FakeControl {
        adds: Mutex<Vec<(String, String, Ipv4Addr)>>,
        removes: Mutex<Vec<(String, String)>>,
    }

    #[async_trait]
    impl WireGuardControl for FakeControl {
        async fn add_peer(
            &self,
            interface: &str,
            public_key: &str,
            ip: Ipv4Addr,
        ) -> Result<(), String> {
            self.adds
                .lock()
                .unwrap()
                .push((interface.into(), public_key.into(), ip));
            Ok(())
        }

        async fn remove_peer(&self, interface: &str, public_key: &str) -> Result<(), String> {
            self.removes
                .lock()
                .unwrap()
                .push((interface.into(), public_key.into()));
            Ok(())
        }
    }

    fn adapter() -> (WireGuardProvisioner, Arc<FakeStore>, Arc<FakeControl>) {
        let config = WireGuardConfig::new(
            "wg0",
            "server-public-key",
            "vpn.example.test:51820",
            "10.66.0.0/24".parse().unwrap(),
            Some("10.66.0.1".into()),
            "0.0.0.0/0, ::/0",
            25,
            [42; 32],
        )
        .unwrap();
        let store = Arc::new(FakeStore::default());
        let control = Arc::new(FakeControl::default());
        (
            WireGuardProvisioner::new(config, store.clone(), control.clone()),
            store,
            control,
        )
    }

    #[test]
    fn private_keys_are_encrypted_at_rest_and_round_trip() {
        let config = WireGuardConfig::new(
            "wg0",
            "server-public-key",
            "vpn.example.test:51820",
            "10.66.0.0/24".parse().unwrap(),
            None,
            "0.0.0.0/0",
            0,
            [42; 32],
        )
        .unwrap();
        let key = [7; 32];
        let ciphertext = config.encrypt_private_key(&key).unwrap();
        assert_ne!(ciphertext.as_slice(), key.as_slice());
        assert_eq!(config.decrypt_private_key(&ciphertext).unwrap(), key);
        assert!(
            WireGuardConfig::new(
                "wg0",
                "server",
                "endpoint",
                "10.66.0.0/24".parse().unwrap(),
                None,
                "0.0.0.0/0",
                0,
                [43; 32]
            )
            .unwrap()
            .decrypt_private_key(&ciphertext)
            .is_err()
        );
    }

    #[tokio::test]
    async fn provisioning_is_idempotent_and_returns_client_config() {
        let (adapter, store, control) = adapter();
        let user = UserId::new("user-1");
        let config = adapter.provision(&user).await.unwrap();
        let repeated = adapter.provision(&user).await.unwrap();
        assert_eq!(config, repeated);
        assert!(config.contains("# PeerId = user-1\n"));
        assert!(config.contains("[Interface]\nPrivateKey = "));
        assert!(config.contains("Address = 10.66.0.2/32"));
        assert!(config.contains("Endpoint = vpn.example.test:51820"));
        assert_eq!(control.adds.lock().unwrap().len(), 2);
        assert_eq!(store.peers.lock().await.len(), 1);
    }

    #[tokio::test]
    async fn deprovision_accepts_the_returned_config_and_is_idempotent() {
        let (adapter, store, control) = adapter();
        let config = adapter.provision(&UserId::new("user-2")).await.unwrap();
        adapter.deprovision(&config).await.unwrap();
        adapter.deprovision("user-2").await.unwrap();
        assert!(store.peers.lock().await.is_empty());
        assert_eq!(control.removes.lock().unwrap().len(), 1);
    }
}
