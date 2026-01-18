use sqlx::PgPool;
use sqlx::postgres::PgPoolOptions;

pub async fn new_pg_pool(database_url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(20)
        .connect(database_url)
        .await
}
