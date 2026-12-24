//! PostgreSQL pool and migration wiring, kept outside the application layer.

use sqlx::postgres::PgPoolOptions;
use sqlx::{PgPool, migrate::Migrator};

pub async fn connect_pool(database_url: &str, max_connections: u32) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(max_connections.max(1))
        .connect(database_url)
        .await
}

pub async fn migrate(pool: &PgPool) -> Result<(), sqlx::migrate::MigrateError> {
    // Resolve relative to the API crate so launching from the repository root works too.
    let migrations_path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("migrations");
    Migrator::new(migrations_path).await?.run(pool).await
}
