
use core::fmt;

use crate::utils;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[derive(sqlx::FromRow)]
pub struct User {
    pub id: String,
    pub created_at: i64,
    pub updated_at: i64,
    pub username: String,
    pub password_hash: String,
    pub email: String,
}

impl User {
    pub fn new(username: String, password_hash: String, email: String) -> User {
        let now_ms = utils::now_ms();

        User {
            id: Uuid::new_v4().to_string(),
            created_at: now_ms,
            updated_at: now_ms,
            username: username,
            password_hash: password_hash,
            email: email,
        }
    }
}

impl fmt::Display for User {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "User {{ id: {}, username: {}, email: {}, created_at: {}, updated_at: {} }}",
            self.id,
            self.username,
            self.email,
            self.created_at,
            self.updated_at
        )
    }
}