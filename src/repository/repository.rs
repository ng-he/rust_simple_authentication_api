use sqlx::{PgPool};
use crate::models;

pub struct UserRepo {
    pool: PgPool,
}

impl UserRepo {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }

    pub async fn create(&self, user: models::User) -> Result<(), sqlx::Error> {
        sqlx::query(
            r#"
            INSERT INTO users(id, created_at, updated_at, username, password_hash, email)
            VALUES ($1, $2, $3, $4, $5, $6)
            "#
        )
        .bind(user.id)
        .bind(user.created_at)
        .bind(user.updated_at)
        .bind(user.username)
        .bind(user.password_hash)
        .bind(user.email)
        .execute(&self.pool)
        .await?;

        Ok(())
    }

    pub async fn find_by_id(&self, id: &str) -> Result<models::User, sqlx::Error> {
        sqlx::query_as::<_, models::User>(
            "SELECT * FROM users WHERE id = $1"
        )
        .bind(id)
        .fetch_one(&self.pool)
        .await
    }

    pub async fn find_by_username(&self, username: &str) -> Result<models::User, sqlx::Error> {
        sqlx::query_as::<_, models::User>(
            "SELECT * FROM users WHERE username = $1"
        )
        .bind(username)
        .fetch_one(&self.pool)
        .await        
    }
}