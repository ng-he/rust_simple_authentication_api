use sqlx::{PgPool, postgres::PgPoolOptions};

pub async fn new_postgres(url: &str) -> Result<PgPool, sqlx::Error> {
    PgPoolOptions::new()
        .max_connections(10)
        .connect(&url)
        .await
}