//! PostgreSQL adapters for the application-owned persistence ports.

use async_trait::async_trait;
use sqlx::{PgPool, Row};
use tokio::sync::mpsc;
use uuid::Uuid;

use crate::application::ports::{
    CredentialRepository, EventPublisher, PaymentRepository, PlanRepository,
    RefreshSessionRepository, RouterHeartbeatRepository, RouterRepository, SessionQueryPort,
    SessionRepository, SubscriptionRepository, UserRepository,
};
use crate::domain::auth::RefreshSession;
use crate::domain::billing::payment::{Payment, PaymentId};
use crate::domain::billing::plan::{Plan, PlanId};
use crate::domain::billing::subscription::{Subscription, SubscriptionId, SubscriptionStatus};
use crate::domain::edge::{
    RouterHealth, RouterHeartbeat, RouterId, RouterRecord, RouterStatus, RouterTelemetry,
};
use crate::domain::error::DomainError;
use crate::domain::events::DomainEvent;
use crate::domain::usage::{
    AccountingSession, Page, PageRequest, SessionId, SessionStatus, UsageCounters,
};
use crate::domain::user::{Email, PasswordCredential, User, UserId, UserRole};

fn persistence_error(error: impl std::fmt::Display) -> DomainError {
    DomainError::Persistence(error.to_string())
}

fn as_i64(value: u64, field: &str) -> Result<i64, DomainError> {
    i64::try_from(value)
        .map_err(|_| DomainError::Persistence(format!("{field} exceeds PostgreSQL BIGINT")))
}

fn as_u64(value: i64, field: &str) -> Result<u64, DomainError> {
    u64::try_from(value)
        .map_err(|_| DomainError::Persistence(format!("negative {field} in database")))
}

fn user_from_row(row: &sqlx::postgres::PgRow) -> Result<User, DomainError> {
    let id: String = row.try_get("id").map_err(persistence_error)?;
    let email: String = row.try_get("email").map_err(persistence_error)?;
    let display_name: String = row.try_get("display_name").map_err(persistence_error)?;
    User::new(UserId::new(id), Email::new(&email)?, display_name)
}

fn plan_from_row(row: &sqlx::postgres::PgRow) -> Result<Plan, DomainError> {
    let id: String = row.try_get("id").map_err(persistence_error)?;
    let name: String = row.try_get("name").map_err(persistence_error)?;
    let price_cents: i64 = row.try_get("price_cents").map_err(persistence_error)?;
    let currency: String = row.try_get("currency").map_err(persistence_error)?;
    let data_limit_bytes: i64 = row.try_get("data_limit_bytes").map_err(persistence_error)?;
    let duration_seconds: i64 = row.try_get("duration_seconds").map_err(persistence_error)?;
    let speed_limit_kbps: i32 = row.try_get("speed_limit_kbps").map_err(persistence_error)?;
    let active: bool = row.try_get("active").map_err(persistence_error)?;
    Plan::rehydrate(
        PlanId::new(id),
        name,
        as_u64(price_cents, "price_cents")?,
        currency,
        as_u64(data_limit_bytes, "data_limit_bytes")?,
        as_u64(duration_seconds, "duration_seconds")?,
        u32::try_from(speed_limit_kbps)
            .map_err(|_| persistence_error("invalid speed_limit_kbps"))?,
        active,
    )
}

fn payment_from_row(row: &sqlx::postgres::PgRow) -> Result<Payment, DomainError> {
    let id: String = row.try_get("id").map_err(persistence_error)?;
    let user_id: String = row.try_get("user_id").map_err(persistence_error)?;
    let amount_cents: i64 = row.try_get("amount_cents").map_err(persistence_error)?;
    let currency: String = row.try_get("currency").map_err(persistence_error)?;
    let reference: String = row.try_get("reference").map_err(persistence_error)?;
    let recorded_at: i64 = row.try_get("recorded_at").map_err(persistence_error)?;
    Payment::new(
        PaymentId::new(id),
        user_id,
        as_u64(amount_cents, "amount_cents")?,
        currency,
        reference,
        as_u64(recorded_at, "recorded_at")?,
    )
}

fn heartbeat_from_row(row: &sqlx::postgres::PgRow) -> Result<RouterHeartbeat, DomainError> {
    let id: String = row.try_get("router_id").map_err(persistence_error)?;
    let status: String = row.try_get("status").map_err(persistence_error)?;
    let seen_at: i64 = row.try_get("seen_at").map_err(persistence_error)?;
    Ok(RouterHeartbeat::new(
        RouterId::new(id)?,
        RouterStatus::parse(&status)?,
        as_u64(seen_at, "seen_at")?,
    ))
}

#[derive(Clone)]
pub struct PostgresUserRepository {
    pool: PgPool,
}

impl PostgresUserRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl UserRepository for PostgresUserRepository {
    async fn insert(&self, user: &User) -> Result<(), DomainError> {
        let result = sqlx::query("INSERT INTO users (id, email, display_name) VALUES ($1, $2, $3)")
            .bind(user.id().as_str())
            .bind(user.email().as_str())
            .bind(user.display_name())
            .execute(&self.pool)
            .await;
        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => Err(
                DomainError::UserAlreadyExists(user.email().as_str().to_string()),
            ),
            Err(error) => Err(persistence_error(error)),
        }
    }

    async fn find_by_email(&self, email: &Email) -> Result<Option<User>, DomainError> {
        let row = sqlx::query("SELECT id, email, display_name FROM users WHERE email = $1")
            .bind(email.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(persistence_error)?;
        row.as_ref().map(user_from_row).transpose()
    }

    async fn find_by_id(&self, id: &UserId) -> Result<Option<User>, DomainError> {
        let row = sqlx::query("SELECT id, email, display_name FROM users WHERE id = $1")
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(persistence_error)?;
        row.as_ref().map(user_from_row).transpose()
    }

    async fn all(&self) -> Result<Vec<User>, DomainError> {
        sqlx::query("SELECT id, email, display_name FROM users ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(persistence_error)?
            .iter()
            .map(user_from_row)
            .collect()
    }
}

#[derive(Clone)]
pub struct PostgresCredentialRepository {
    pool: PgPool,
}

impl PostgresCredentialRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl CredentialRepository for PostgresCredentialRepository {
    async fn insert(&self, credential: &PasswordCredential) -> Result<(), DomainError> {
        let role = credential.role().as_str();
        let mut tx = self.pool.begin().await.map_err(persistence_error)?;
        sqlx::query(
            "INSERT INTO credentials (user_id, password_hash, role_name) VALUES ($1, $2, $3)",
        )
        .bind(credential.user_id().as_str())
        .bind(credential.password_hash())
        .bind(role)
        .execute(&mut *tx)
        .await
        .map_err(|error| match error {
            sqlx::Error::Database(database_error)
                if database_error.code().as_deref() == Some("23505") =>
            {
                DomainError::Persistence("credential already exists".into())
            }
            other => persistence_error(other),
        })?;
        sqlx::query(
            "INSERT INTO user_roles (user_id, role_name) VALUES ($1, $2) ON CONFLICT DO NOTHING",
        )
        .bind(credential.user_id().as_str())
        .bind(role)
        .execute(&mut *tx)
        .await
        .map_err(persistence_error)?;
        tx.commit().await.map_err(persistence_error)
    }

    async fn find_by_user_id(
        &self,
        user_id: &UserId,
    ) -> Result<Option<PasswordCredential>, DomainError> {
        let row = sqlx::query(
            "SELECT user_id, password_hash, role_name FROM credentials WHERE user_id = $1",
        )
        .bind(user_id.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(persistence_error)?;
        row.map(|row| {
            let id: String = row.try_get("user_id").map_err(persistence_error)?;
            let hash: String = row.try_get("password_hash").map_err(persistence_error)?;
            let role_raw: String = row.try_get("role_name").map_err(persistence_error)?;
            let role = UserRole::parse(&role_raw)
                .ok_or_else(|| persistence_error(format!("unknown user role: {role_raw}")))?;
            PasswordCredential::new(UserId::new(id), hash, role)
        })
        .transpose()
    }
}

#[derive(Clone)]
pub struct PostgresRefreshSessionRepository {
    pool: PgPool,
}

impl PostgresRefreshSessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RefreshSessionRepository for PostgresRefreshSessionRepository {
    async fn insert(&self, session: &RefreshSession) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO refresh_sessions (id, user_id, role_name, expires_at) VALUES ($1, $2, $3, $4)")
            .bind(session.id()).bind(session.user_id().as_str()).bind(session.role().as_str())
            .bind(as_i64(session.expires_at(), "refresh session expiry")?)
            .execute(&self.pool).await.map_err(persistence_error)?;
        Ok(())
    }

    async fn find_by_id(&self, id: &str) -> Result<Option<RefreshSession>, DomainError> {
        let row = sqlx::query("SELECT id, user_id, role_name, expires_at, revoked_at FROM refresh_sessions WHERE id = $1")
            .bind(id).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.map(|row| {
            let id: String = row.try_get("id").map_err(persistence_error)?;
            let user_id: String = row.try_get("user_id").map_err(persistence_error)?;
            let role_raw: String = row.try_get("role_name").map_err(persistence_error)?;
            let role = UserRole::parse(&role_raw)
                .ok_or_else(|| persistence_error(format!("unknown user role: {role_raw}")))?;
            let expires_at: i64 = row.try_get("expires_at").map_err(persistence_error)?;
            let revoked_at: Option<chrono::DateTime<chrono::Utc>> =
                row.try_get("revoked_at").map_err(persistence_error)?;
            let mut session = RefreshSession::new(
                id,
                UserId::new(user_id),
                role,
                as_u64(expires_at, "refresh session expiry")?,
            )?;
            if revoked_at.is_some() {
                session.revoke();
            }
            Ok(session)
        })
        .transpose()
    }

    async fn revoke(&self, id: &str) -> Result<bool, DomainError> {
        let result = sqlx::query("UPDATE refresh_sessions SET revoked_at = now() WHERE id = $1 AND revoked_at IS NULL AND expires_at > extract(epoch from now())::bigint")
            .bind(id).execute(&self.pool).await.map_err(persistence_error)?;
        Ok(result.rows_affected() == 1)
    }
}

#[derive(Clone)]
pub struct PostgresPlanRepository {
    pool: PgPool,
}

impl PostgresPlanRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PlanRepository for PostgresPlanRepository {
    async fn find_by_id(&self, id: &PlanId) -> Result<Option<Plan>, DomainError> {
        let row = sqlx::query("SELECT id, name, price_cents, currency, data_limit_bytes, duration_seconds, speed_limit_kbps, active FROM plans WHERE id = $1")
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(persistence_error)?;
        row.as_ref().map(plan_from_row).transpose()
    }
    async fn insert(&self, plan: &Plan) -> Result<(), DomainError> {
        let price_cents = as_i64(plan.price_cents(), "price_cents")?;
        let data_limit_bytes = as_i64(plan.data_limit_bytes(), "data_limit_bytes")?;
        let duration_seconds = as_i64(plan.duration_seconds(), "duration_seconds")?;
        let speed_limit_kbps = i32::try_from(plan.speed_limit_kbps())
            .map_err(|_| persistence_error("speed_limit_kbps exceeds PostgreSQL INTEGER"))?;
        let result = sqlx::query(
            "INSERT INTO plans (id, name, price_cents, currency, data_limit_bytes, duration_seconds, speed_limit_kbps, active) VALUES ($1, $2, $3, $4, $5, $6, $7, $8)",
        )
        .bind(plan.id().as_str())
        .bind(plan.name())
        .bind(price_cents)
        .bind(plan.currency())
        .bind(data_limit_bytes)
        .bind(duration_seconds)
        .bind(speed_limit_kbps)
        .bind(plan.is_active())
        .execute(&self.pool)
        .await;
        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
                Err(DomainError::InvalidPlan)
            }
            Err(error) => Err(persistence_error(error)),
        }
    }
    async fn save(&self, plan: &Plan) -> Result<(), DomainError> {
        let price_cents = as_i64(plan.price_cents(), "price_cents")?;
        let data_limit_bytes = as_i64(plan.data_limit_bytes(), "data_limit_bytes")?;
        let duration_seconds = as_i64(plan.duration_seconds(), "duration_seconds")?;
        let speed_limit_kbps = i32::try_from(plan.speed_limit_kbps())
            .map_err(|_| persistence_error("speed_limit_kbps exceeds PostgreSQL INTEGER"))?;
        let res = sqlx::query(
            "UPDATE plans SET name = $2, price_cents = $3, currency = $4, data_limit_bytes = $5, duration_seconds = $6, speed_limit_kbps = $7, active = $8 WHERE id = $1",
        )
        .bind(plan.id().as_str())
        .bind(plan.name())
        .bind(price_cents)
        .bind(plan.currency())
        .bind(data_limit_bytes)
        .bind(duration_seconds)
        .bind(speed_limit_kbps)
        .bind(plan.is_active())
        .execute(&self.pool)
        .await
        .map_err(persistence_error)?;
        if res.rows_affected() == 0 {
            return Err(DomainError::PlanNotFound(plan.id().as_str().to_string()));
        }
        Ok(())
    }
    async fn delete(&self, id: &PlanId) -> Result<bool, DomainError> {
        let res = sqlx::query("DELETE FROM plans WHERE id = $1")
            .bind(id.as_str())
            .execute(&self.pool)
            .await
            .map_err(persistence_error)?;
        Ok(res.rows_affected() > 0)
    }
    async fn all(&self) -> Result<Vec<Plan>, DomainError> {
        sqlx::query("SELECT id, name, price_cents, currency, data_limit_bytes, duration_seconds, speed_limit_kbps, active FROM plans ORDER BY id")
            .fetch_all(&self.pool)
            .await
            .map_err(persistence_error)?
            .iter()
            .map(plan_from_row)
            .collect()
    }
}

#[derive(Clone)]
pub struct PostgresPaymentRepository {
    pool: PgPool,
}

impl PostgresPaymentRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl PaymentRepository for PostgresPaymentRepository {
    async fn find_by_reference(&self, reference: &str) -> Result<Option<Payment>, DomainError> {
        let row = sqlx::query("SELECT id, user_id, amount_cents, currency, reference, recorded_at FROM payments WHERE reference = $1")
            .bind(reference).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.as_ref().map(payment_from_row).transpose()
    }

    async fn insert(&self, payment: &Payment) -> Result<(), DomainError> {
        let amount_cents = as_i64(payment.amount_cents(), "amount_cents")?;
        let recorded_at = as_i64(payment.recorded_at(), "recorded_at")?;
        let result = sqlx::query("INSERT INTO payments (id, user_id, amount_cents, currency, reference, status, recorded_at) VALUES ($1, $2, $3, $4, $5, $6, $7)")
            .bind(payment.id().as_str()).bind(payment.user_id()).bind(amount_cents).bind(payment.currency())
            .bind(payment.reference()).bind(payment.status().as_str()).bind(recorded_at)
            .execute(&self.pool).await;
        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
                Err(DomainError::InvalidPayment(format!(
                    "duplicate payment reference: {}",
                    payment.reference()
                )))
            }
            Err(error) => Err(persistence_error(error)),
        }
    }

    async fn all(&self) -> Result<Vec<Payment>, DomainError> {
        sqlx::query("SELECT id, user_id, amount_cents, currency, reference, recorded_at FROM payments ORDER BY recorded_at, id")
            .fetch_all(&self.pool).await.map_err(persistence_error)?
            .iter().map(payment_from_row).collect()
    }
}

#[derive(Clone)]
pub struct PostgresRouterHeartbeatRepository {
    pool: PgPool,
}

impl PostgresRouterHeartbeatRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RouterHeartbeatRepository for PostgresRouterHeartbeatRepository {
    async fn upsert(&self, heartbeat: &RouterHeartbeat) -> Result<(), DomainError> {
        let seen_at = as_i64(heartbeat.seen_at(), "seen_at")?;
        sqlx::query("INSERT INTO router_heartbeats (router_id, status, seen_at) VALUES ($1, $2, $3) ON CONFLICT (router_id) DO UPDATE SET status = EXCLUDED.status, seen_at = EXCLUDED.seen_at")
            .bind(heartbeat.router_id().as_str()).bind(heartbeat.status().as_str()).bind(seen_at)
            .execute(&self.pool).await.map_err(persistence_error)?;
        Ok(())
    }

    async fn find_by_id(
        &self,
        router_id: &RouterId,
    ) -> Result<Option<RouterHeartbeat>, DomainError> {
        let row = sqlx::query(
            "SELECT router_id, status, seen_at FROM router_heartbeats WHERE router_id = $1",
        )
        .bind(router_id.as_str())
        .fetch_optional(&self.pool)
        .await
        .map_err(persistence_error)?;
        row.as_ref().map(heartbeat_from_row).transpose()
    }

    async fn all(&self) -> Result<Vec<RouterHeartbeat>, DomainError> {
        sqlx::query("SELECT router_id, status, seen_at FROM router_heartbeats ORDER BY router_id")
            .fetch_all(&self.pool)
            .await
            .map_err(persistence_error)?
            .iter()
            .map(heartbeat_from_row)
            .collect()
    }
}

#[derive(Clone)]
pub struct PostgresSubscriptionRepository {
    pool: PgPool,
}

impl PostgresSubscriptionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

fn subscription_from_row(row: &sqlx::postgres::PgRow) -> Result<Subscription, DomainError> {
    let id: String = row.try_get("id").map_err(persistence_error)?;
    let user_id: String = row.try_get("user_id").map_err(persistence_error)?;
    let plan_id: String = row.try_get("plan_id").map_err(persistence_error)?;
    let data_limit_bytes: i64 = row.try_get("data_limit_bytes").map_err(persistence_error)?;
    let used_bytes: i64 = row.try_get("used_bytes").map_err(persistence_error)?;
    let started_at: i64 = row.try_get("started_at").map_err(persistence_error)?;
    let expires_at: i64 = row.try_get("expires_at").map_err(persistence_error)?;
    let payment_reference: String = row
        .try_get("payment_reference")
        .map_err(persistence_error)?;
    let status_raw: String = row.try_get("status").map_err(persistence_error)?;
    Subscription::rehydrate(
        SubscriptionId::new(id),
        user_id,
        PlanId::new(plan_id),
        as_u64(data_limit_bytes, "data_limit_bytes")?,
        as_u64(used_bytes, "used_bytes")?,
        as_u64(started_at, "started_at")?,
        as_u64(expires_at, "expires_at")?,
        payment_reference,
        SubscriptionStatus::parse(&status_raw)?,
    )
}

#[async_trait]
impl SubscriptionRepository for PostgresSubscriptionRepository {
    async fn find_by_id(&self, id: &SubscriptionId) -> Result<Option<Subscription>, DomainError> {
        let row = sqlx::query("SELECT id, user_id, plan_id, data_limit_bytes, used_bytes, started_at, expires_at, payment_reference, status FROM subscriptions WHERE id = $1")
            .bind(id.as_str()).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.as_ref().map(subscription_from_row).transpose()
    }

    async fn find_active_by_user(
        &self,
        user_id: &str,
    ) -> Result<Option<Subscription>, DomainError> {
        let row = sqlx::query("SELECT id, user_id, plan_id, data_limit_bytes, used_bytes, started_at, expires_at, payment_reference, status FROM subscriptions WHERE user_id = $1 AND status = 'active' ORDER BY expires_at DESC LIMIT 1")
            .bind(user_id).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.as_ref().map(subscription_from_row).transpose()
    }

    async fn find_by_payment_reference(
        &self,
        reference: &str,
    ) -> Result<Option<Subscription>, DomainError> {
        let row = sqlx::query("SELECT id, user_id, plan_id, data_limit_bytes, used_bytes, started_at, expires_at, payment_reference, status FROM subscriptions WHERE payment_reference = $1")
            .bind(reference).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.as_ref().map(subscription_from_row).transpose()
    }

    async fn find_by_user_and_plan(
        &self,
        user_id: &str,
        plan_id: &PlanId,
    ) -> Result<Option<Subscription>, DomainError> {
        let row = sqlx::query("SELECT id, user_id, plan_id, data_limit_bytes, used_bytes, started_at, expires_at, payment_reference, status FROM subscriptions WHERE user_id = $1 AND plan_id = $2")
            .bind(user_id).bind(plan_id.as_str()).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.as_ref().map(subscription_from_row).transpose()
    }

    async fn insert(&self, subscription: &Subscription) -> Result<(), DomainError> {
        sqlx::query("INSERT INTO subscriptions (id, user_id, plan_id, data_limit_bytes, used_bytes, started_at, expires_at, payment_reference, status) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9)")
            .bind(subscription.id().as_str())
            .bind(subscription.user_id())
            .bind(subscription.plan_id().as_str())
            .bind(as_i64(subscription.data_limit_bytes(), "data_limit_bytes")?)
            .bind(as_i64(subscription.used_bytes(), "used_bytes")?)
            .bind(as_i64(subscription.started_at(), "started_at")?)
            .bind(as_i64(subscription.expires_at(), "expires_at")?)
            .bind(subscription.payment_reference())
            .bind(subscription.status().as_str())
            .execute(&self.pool).await.map_err(persistence_error)?;
        Ok(())
    }

    async fn save(&self, subscription: &Subscription) -> Result<(), DomainError> {
        sqlx::query("UPDATE subscriptions SET used_bytes = $2, status = $3 WHERE id = $1")
            .bind(subscription.id().as_str())
            .bind(as_i64(subscription.used_bytes(), "used_bytes")?)
            .bind(subscription.status().as_str())
            .execute(&self.pool)
            .await
            .map_err(persistence_error)?;
        Ok(())
    }
}

fn usage_session_from_row(row: &sqlx::postgres::PgRow) -> Result<AccountingSession, DomainError> {
    let id: String = row.try_get("session_id").map_err(persistence_error)?;
    let username: String = row.try_get("username").map_err(persistence_error)?;
    let nas_ip_address: Option<String> =
        row.try_get("nas_ip_address").map_err(persistence_error)?;
    let framed_ip_address: Option<String> = row
        .try_get("framed_ip_address")
        .map_err(persistence_error)?;
    let started_at: chrono::DateTime<chrono::Utc> =
        row.try_get("started_at").map_err(persistence_error)?;
    let stopped_at: Option<chrono::DateTime<chrono::Utc>> =
        row.try_get("stopped_at").map_err(persistence_error)?;
    let input_bytes: i64 = row.try_get("input_bytes").map_err(persistence_error)?;
    let output_bytes: i64 = row.try_get("output_bytes").map_err(persistence_error)?;
    AccountingSession::new(
        SessionId::new(id)?,
        username,
        nas_ip_address,
        framed_ip_address,
        as_u64(started_at.timestamp(), "session start time")?,
        stopped_at
            .map(|timestamp| as_u64(timestamp.timestamp(), "session stop time"))
            .transpose()?,
        UsageCounters::new(
            as_u64(input_bytes, "session input bytes")?,
            as_u64(output_bytes, "session output bytes")?,
        ),
    )
}

/// Query adapter for the API-owned usage session table. Deployments that use
/// FreeRADIUS `radacct` can instead inject `FreeRadiusRadacctReader`.
#[derive(Clone)]
pub struct PostgresUsageSessionRepository {
    pool: PgPool,
}

impl PostgresUsageSessionRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

const USAGE_SESSION_COLUMNS: &str = "us.id AS session_id, u.email AS username, NULL::text AS nas_ip_address, NULL::text AS framed_ip_address, us.started_at, us.ended_at AS stopped_at, us.bytes_in AS input_bytes, us.bytes_out AS output_bytes";

#[async_trait]
impl SessionRepository for PostgresUsageSessionRepository {
    async fn find_session(&self, id: &SessionId) -> Result<Option<AccountingSession>, DomainError> {
        let query = format!(
            "SELECT {USAGE_SESSION_COLUMNS} FROM usage_sessions us JOIN users u ON u.id = us.user_id WHERE us.id = $1"
        );
        let row = sqlx::query(&query)
            .bind(id.as_str())
            .fetch_optional(&self.pool)
            .await
            .map_err(persistence_error)?;
        row.as_ref().map(usage_session_from_row).transpose()
    }
}

#[async_trait]
impl SessionQueryPort for PostgresUsageSessionRepository {
    async fn list_sessions(
        &self,
        page: PageRequest,
        status: Option<SessionStatus>,
    ) -> Result<Page<AccountingSession>, DomainError> {
        let offset = i64::try_from(page.offset()).map_err(|_| {
            DomainError::InvalidPagination("requested page offset is too large".into())
        })?;
        let status = status.map(SessionStatus::as_str);
        let filter = "($1::text IS NULL OR ($1 = 'active' AND us.ended_at IS NULL) OR ($1 = 'stopped' AND us.ended_at IS NOT NULL))";
        let count_query = format!("SELECT COUNT(*) FROM usage_sessions us WHERE {filter}");
        let total: i64 = sqlx::query_scalar(&count_query)
            .bind(status)
            .fetch_one(&self.pool)
            .await
            .map_err(persistence_error)?;
        let query = format!(
            "SELECT {USAGE_SESSION_COLUMNS} FROM usage_sessions us JOIN users u ON u.id = us.user_id WHERE {filter} ORDER BY us.started_at DESC, us.id LIMIT $2 OFFSET $3"
        );
        let rows = sqlx::query(&query)
            .bind(status)
            .bind(i64::from(page.page_size()))
            .bind(offset)
            .fetch_all(&self.pool)
            .await
            .map_err(persistence_error)?;
        let items = rows
            .iter()
            .map(usage_session_from_row)
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Page::new(
            items,
            page,
            as_u64(total.max(0), "session count")?,
        ))
    }
}

/// Durable event adapter. A bounded Tokio worker keeps the synchronous port
/// unchanged while writing published domain facts to the PostgreSQL outbox.
#[derive(Clone)]
pub struct PostgresOutboxPublisher {
    sender: mpsc::UnboundedSender<DomainEvent>,
}

impl PostgresOutboxPublisher {
    pub fn new(pool: PgPool) -> Self {
        let (sender, mut receiver) = mpsc::unbounded_channel::<DomainEvent>();
        tokio::spawn(async move {
            while let Some(event) = receiver.recv().await {
                let (event_type, payload) = event_payload(&event);
                if let Err(error) = sqlx::query(
                    "INSERT INTO outbox_events (id, event_type, payload) VALUES ($1, $2, $3)",
                )
                .bind(Uuid::new_v4())
                .bind(event_type)
                .bind(payload)
                .execute(&pool)
                .await
                {
                    tracing_error(&error);
                }
            }
        });
        Self { sender }
    }
}

impl EventPublisher for PostgresOutboxPublisher {
    fn publish(&self, event: DomainEvent) {
        let _ = self.sender.send(event);
    }
}

fn tracing_error(error: &sqlx::Error) {
    eprintln!("failed to persist outbox event: {error}");
}

fn event_payload(event: &DomainEvent) -> (&'static str, serde_json::Value) {
    match event {
        DomainEvent::UserRegistered { user_id, email } => (
            "user_registered",
            serde_json::json!({"user_id": user_id, "email": email}),
        ),
        DomainEvent::PlanCreated { plan_id, name } => (
            "plan_created",
            serde_json::json!({"plan_id": plan_id, "name": name}),
        ),
        DomainEvent::SubscriptionPurchased {
            subscription_id,
            user_id,
            plan_id,
            data_limit_bytes,
            expires_at,
        } => (
            "subscription_purchased",
            serde_json::json!({
                "subscription_id": subscription_id,
                "user_id": user_id,
                "plan_id": plan_id,
                "data_limit_bytes": data_limit_bytes,
                "expires_at": expires_at,
            }),
        ),
        DomainEvent::SubscriptionQuotaExhausted {
            subscription_id,
            user_id,
        } => (
            "subscription_quota_exhausted",
            serde_json::json!({"subscription_id": subscription_id, "user_id": user_id}),
        ),
        DomainEvent::PaymentRecorded {
            payment_id,
            user_id,
            amount_cents,
            currency,
            reference,
        } => (
            "payment_recorded",
            serde_json::json!({"payment_id": payment_id, "user_id": user_id, "amount_cents": amount_cents, "currency": currency, "reference": reference}),
        ),
        DomainEvent::RouterRegistered {
            router_id,
            name,
            site,
        } => (
            "router_registered",
            serde_json::json!({"router_id": router_id, "name": name, "site": site}),
        ),
        DomainEvent::RouterHeartbeatReceived {
            router_id,
            status,
            seen_at,
        } => (
            "router_heartbeat_received",
            serde_json::json!({"router_id": router_id, "status": status, "seen_at": seen_at}),
        ),
        DomainEvent::VpnTunnelConnected {
            session_id,
            user_id,
            subscription_id,
            router_id,
        } => (
            "vpn_tunnel_connected",
            serde_json::json!({
                "session_id": session_id,
                "user_id": user_id,
                "subscription_id": subscription_id,
                "router_id": router_id,
            }),
        ),
        DomainEvent::VpnTunnelDisconnected {
            session_id,
            user_id,
            reason,
        } => (
            "vpn_tunnel_disconnected",
            serde_json::json!({"session_id": session_id, "user_id": user_id, "reason": reason}),
        ),
        DomainEvent::AccessProvisioned {
            subscription_id,
            peer_key,
        } => (
            "access_provisioned",
            serde_json::json!({"subscription_id": subscription_id, "peer_key": peer_key}),
        ),
        DomainEvent::AccessProvisionFailed {
            subscription_id,
            reason,
        } => (
            "access_provision_failed",
            serde_json::json!({"subscription_id": subscription_id, "reason": reason}),
        ),
    }
}

fn router_record_from_row(row: &sqlx::postgres::PgRow) -> Result<RouterRecord, DomainError> {
    let id: String = row.try_get("id").map_err(persistence_error)?;
    let name: String = row.try_get("name").map_err(persistence_error)?;
    let site: String = row.try_get("site").map_err(persistence_error)?;
    let model: String = row.try_get("model").map_err(persistence_error)?;
    let management_address: String = row
        .try_get("management_address")
        .map_err(persistence_error)?;
    let platform: String = row.try_get("platform").map_err(persistence_error)?;
    let latitude: Option<f64> = row.try_get("latitude").map_err(persistence_error)?;
    let longitude: Option<f64> = row.try_get("longitude").map_err(persistence_error)?;
    let notes: String = row.try_get("notes").map_err(persistence_error)?;
    let created_at: chrono::DateTime<chrono::Utc> =
        row.try_get("created_at").map_err(persistence_error)?;
    let max_peers: i32 = row.try_get("max_peers").map_err(persistence_error)?;
    let bandwidth_mbps: i32 = row.try_get("bandwidth_mbps").map_err(persistence_error)?;
    let active_peers: i32 = row.try_get("active_peers").map_err(persistence_error)?;
    let wan_up: bool = row.try_get("wan_up").map_err(persistence_error)?;
    let tunnel_up: bool = row.try_get("tunnel_up").map_err(persistence_error)?;
    let cpu_percent: i16 = row.try_get("cpu_percent").map_err(persistence_error)?;
    let health_raw: String = row.try_get("health").map_err(persistence_error)?;
    let last_seen_at: i64 = row.try_get("last_seen_at").map_err(persistence_error)?;

    let router_id = RouterId::new(id)?;
    let mut rec = RouterRecord::new(
        router_id.clone(),
        name,
        site,
        model,
        management_address,
        platform,
        latitude,
        longitude,
        notes,
        as_u64(created_at.timestamp(), "router created_at")?,
        u32::try_from(max_peers).unwrap_or(50),
        u32::try_from(bandwidth_mbps).unwrap_or(100),
    )?;
    if last_seen_at > 0 {
        let telemetry = RouterTelemetry::new(
            router_id,
            RouterHealth::parse(&health_raw).unwrap_or(RouterHealth::Offline),
            wan_up,
            tunnel_up,
            u8::try_from(cpu_percent).unwrap_or(0).min(100),
            u32::try_from(active_peers).unwrap_or(0),
            as_u64(last_seen_at, "last_seen_at")?,
        )?;
        rec.apply_telemetry(&telemetry);
    }
    Ok(rec)
}

#[derive(Clone)]
pub struct PostgresRouterRepository {
    pool: PgPool,
}

impl PostgresRouterRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

#[async_trait]
impl RouterRepository for PostgresRouterRepository {
    async fn insert(&self, router: &RouterRecord) -> Result<(), DomainError> {
        let created_at =
            chrono::DateTime::<chrono::Utc>::from_timestamp(router.created_at() as i64, 0)
                .unwrap_or_else(chrono::Utc::now);
        let result = sqlx::query("INSERT INTO routers (id, name, site, model, management_address, platform, latitude, longitude, notes, created_at, max_peers, bandwidth_mbps, health) VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9,$10,$11,$12,$13)")
            .bind(router.router_id().as_str())
            .bind(router.name())
            .bind(router.site())
            .bind(router.model())
            .bind(router.management_address())
            .bind(router.platform())
            .bind(router.latitude())
            .bind(router.longitude())
            .bind(router.notes())
            .bind(created_at)
            .bind(i32::try_from(router.max_peers()).unwrap_or(50))
            .bind(i32::try_from(router.bandwidth_mbps()).unwrap_or(100))
            .bind(router.health().as_str())
            .execute(&self.pool).await;
        match result {
            Ok(_) => Ok(()),
            Err(sqlx::Error::Database(error)) if error.code().as_deref() == Some("23505") => {
                Err(DomainError::InvalidRouterHeartbeat(format!(
                    "router already exists: {}",
                    router.router_id().as_str()
                )))
            }
            Err(error) => Err(persistence_error(error)),
        }
    }

    async fn save(&self, router: &RouterRecord) -> Result<(), DomainError> {
        sqlx::query("UPDATE routers SET max_peers = $2, bandwidth_mbps = $3, active_peers = $4, wan_up = $5, tunnel_up = $6, cpu_percent = $7, health = $8, last_seen_at = $9 WHERE id = $1")
            .bind(router.router_id().as_str())
            .bind(i32::try_from(router.max_peers()).unwrap_or(50))
            .bind(i32::try_from(router.bandwidth_mbps()).unwrap_or(100))
            .bind(i32::try_from(router.active_peers()).unwrap_or(0))
            .bind(router.wan_up())
            .bind(router.tunnel_up())
            .bind(i16::from(router.cpu_percent()))
            .bind(router.health().as_str())
            .bind(as_i64(router.last_seen_at(), "last_seen_at")?)
            .execute(&self.pool)
            .await
            .map_err(persistence_error)?;
        Ok(())
    }

    async fn find_by_id(&self, router_id: &RouterId) -> Result<Option<RouterRecord>, DomainError> {
        let row = sqlx::query("SELECT id, name, site, model, management_address, platform, latitude, longitude, notes, created_at, max_peers, bandwidth_mbps, active_peers, wan_up, tunnel_up, cpu_percent, health, last_seen_at FROM routers WHERE id = $1")
            .bind(router_id.as_str()).fetch_optional(&self.pool).await.map_err(persistence_error)?;
        row.as_ref().map(router_record_from_row).transpose()
    }

    async fn all(&self) -> Result<Vec<RouterRecord>, DomainError> {
        sqlx::query("SELECT id, name, site, model, management_address, platform, latitude, longitude, notes, created_at, max_peers, bandwidth_mbps, active_peers, wan_up, tunnel_up, cpu_percent, health, last_seen_at FROM routers ORDER BY created_at DESC")
            .fetch_all(&self.pool).await.map_err(persistence_error)?
            .iter().map(router_record_from_row).collect()
    }

    async fn record_telemetry(&self, telemetry: &RouterTelemetry) -> Result<(), DomainError> {
        let effective_health = if !telemetry.wan_up() || !telemetry.tunnel_up() {
            RouterHealth::Failed
        } else {
            telemetry.health()
        };
        sqlx::query("UPDATE routers SET active_peers = $2, wan_up = $3, tunnel_up = $4, cpu_percent = $5, health = $6, last_seen_at = $7 WHERE id = $1")
            .bind(telemetry.router_id().as_str())
            .bind(i32::try_from(telemetry.active_peers()).unwrap_or(0))
            .bind(telemetry.wan_up())
            .bind(telemetry.tunnel_up())
            .bind(i16::from(telemetry.cpu_percent()))
            .bind(effective_health.as_str())
            .bind(as_i64(telemetry.seen_at(), "seen_at")?)
            .execute(&self.pool)
            .await
            .map_err(persistence_error)?;
        Ok(())
    }
}
