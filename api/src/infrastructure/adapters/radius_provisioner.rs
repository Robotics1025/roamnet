//! FreeRADIUS SQL provisioning adapter.
//!
//! Provisioning adds a standard `radusergroup` membership where `username` is
//! the RoamNet user ID and `groupname` is the subscription ID. The operator must
//! define each subscription group in FreeRADIUS policy as appropriate.

use std::sync::Arc;

use async_trait::async_trait;
use sqlx::{PgPool, postgres::PgPoolOptions};

use crate::application::ports::RadiusProvisioner;
use crate::domain::error::DomainError;
use crate::domain::user::UserId;

/// Narrow persistence seam so the port adapter can be tested without a running
/// FreeRADIUS/PostgreSQL service.
#[async_trait]
pub trait RadiusMembershipStore: Send + Sync {
    async fn provision_membership(
        &self,
        user_id: &str,
        subscription_id: &str,
    ) -> Result<(), DomainError>;
    async fn remove_subscription(&self, subscription_id: &str) -> Result<(), DomainError>;
}

/// FreeRADIUS's stock PostgreSQL schema adapter (`radusergroup`).
#[derive(Clone)]
pub struct PgRadiusMembershipStore {
    pool: PgPool,
}

impl PgRadiusMembershipStore {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RadiusMembershipStore for PgRadiusMembershipStore {
    async fn provision_membership(
        &self,
        user_id: &str,
        subscription_id: &str,
    ) -> Result<(), DomainError> {
        let mut tx = self.pool.begin().await.map_err(persistence_error)?;
        // FreeRADIUS's stock table has no unique constraint on this pair. Lock
        // per subscription, then replace it atomically to make retries safe.
        sqlx::query("SELECT pg_advisory_xact_lock(hashtext($1))")
            .bind(subscription_id)
            .execute(&mut *tx)
            .await
            .map_err(persistence_error)?;
        sqlx::query("DELETE FROM radusergroup WHERE groupname = $1")
            .bind(subscription_id)
            .execute(&mut *tx)
            .await
            .map_err(persistence_error)?;
        sqlx::query("INSERT INTO radusergroup (username, groupname, priority) VALUES ($1, $2, 0)")
            .bind(user_id)
            .bind(subscription_id)
            .execute(&mut *tx)
            .await
            .map_err(persistence_error)?;
        tx.commit().await.map_err(persistence_error)
    }

    async fn remove_subscription(&self, subscription_id: &str) -> Result<(), DomainError> {
        sqlx::query("DELETE FROM radusergroup WHERE groupname = $1")
            .bind(subscription_id)
            .execute(&self.pool)
            .await
            .map_err(persistence_error)?;
        Ok(())
    }
}

pub struct SqlRadiusProvisioner {
    store: Arc<dyn RadiusMembershipStore>,
}

impl SqlRadiusProvisioner {
    pub fn new(store: Arc<dyn RadiusMembershipStore>) -> Self {
        Self { store }
    }
    pub fn postgres(pool: PgPool) -> Self {
        Self::new(Arc::new(PgRadiusMembershipStore::new(pool)))
    }
    pub async fn connect(database_url: &str, max_connections: u32) -> Result<Self, DomainError> {
        let pool = PgPoolOptions::new()
            .max_connections(max_connections)
            .connect(database_url)
            .await
            .map_err(persistence_error)?;
        Ok(Self::postgres(pool))
    }
}

#[async_trait]
impl RadiusProvisioner for SqlRadiusProvisioner {
    async fn provision(&self, user_id: &UserId, subscription_id: &str) -> Result<(), DomainError> {
        self.store
            .provision_membership(user_id.as_str(), subscription_id)
            .await
    }
    async fn deprovision(&self, subscription_id: &str) -> Result<(), DomainError> {
        self.store.remove_subscription(subscription_id).await
    }
}

fn persistence_error(error: impl std::fmt::Display) -> DomainError {
    DomainError::Persistence(format!("FreeRADIUS SQL operation failed: {error}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use tokio::sync::Mutex;

    #[derive(Default)]
    struct FakeMembershipStore {
        memberships: Mutex<HashMap<String, String>>,
    }

    #[async_trait]
    impl RadiusMembershipStore for FakeMembershipStore {
        async fn provision_membership(
            &self,
            user_id: &str,
            subscription_id: &str,
        ) -> Result<(), DomainError> {
            self.memberships
                .lock()
                .await
                .insert(subscription_id.into(), user_id.into());
            Ok(())
        }
        async fn remove_subscription(&self, subscription_id: &str) -> Result<(), DomainError> {
            self.memberships.lock().await.remove(subscription_id);
            Ok(())
        }
    }

    #[tokio::test]
    async fn provisioning_and_deprovisioning_are_idempotent() {
        let store = Arc::new(FakeMembershipStore::default());
        let adapter = SqlRadiusProvisioner::new(store.clone());
        let user = UserId::new("user-1");
        adapter.provision(&user, "subscription-1").await.unwrap();
        adapter.provision(&user, "subscription-1").await.unwrap();
        assert_eq!(
            store
                .memberships
                .lock()
                .await
                .get("subscription-1")
                .map(String::as_str),
            Some("user-1")
        );
        adapter.deprovision("subscription-1").await.unwrap();
        adapter.deprovision("subscription-1").await.unwrap();
        assert!(store.memberships.lock().await.is_empty());
    }
}
