use std::sync::Arc;

use argon2::{PasswordHasher, PasswordVerifier, password_hash::{self, SaltString}};
use chrono::{Duration, Utc};
use rand_core::OsRng;

use crate::{auth::auth, models, repository::{self, UserRepo}, usecase::errors::AuthenticateError};

pub struct AuthenticateUC {
    user_repo: repository::UserRepo,
    token_maker: Arc<dyn auth::TokenMaker>,
}

impl AuthenticateUC {
    pub fn new(user_repo: UserRepo, token_maker: Arc<dyn auth::TokenMaker>) -> Self {
        AuthenticateUC { user_repo: user_repo, token_maker: token_maker }
    }

    pub async fn register(&self, username: String, password: String, email: String) -> Result<(), AuthenticateError> {
        let salt = SaltString::generate(&mut OsRng);
        let argon2 = argon2::Argon2::default();

        let password_hash = argon2
            .hash_password(password.as_bytes(), &salt)
            .map_err(|_| AuthenticateError::HashPasswordFailed)?
            .to_string();

        let user = models::User::new(username, password_hash, email);

        self.user_repo
            .create(user)
            .await
            .map_err(|_| AuthenticateError::RegisterFailed)?;

        Ok(())
    }

    pub async fn login(&self, username: String, password: String) -> Result<String, AuthenticateError> {
        let user = self.user_repo.find_by_username(&username)
            .await
            .map_err(|err| {
                println!("login err: {}", err);
                AuthenticateError::LoginFailed
            })?;

        let argon2 = argon2::Argon2::default();
        let password_hash = argon2::PasswordHash::new(&user.password_hash.as_str())
            .map_err(|err| {
                println!("login err: {}", err);
                AuthenticateError::LoginFailed
            })?;
        
        argon2.verify_password(password.as_bytes(), &password_hash)
            .map_err(|err| {
                println!("login err: {}", err);
                AuthenticateError::LoginFailed
            })?;

        let expiration = Utc::now()
            .checked_add_signed(Duration::hours(24))
            .unwrap()
            .timestamp() as usize;

        let claims = auth::Claims {
            sub: user.id.to_string(),
            exp: expiration,
        };

        self.token_maker
            .create(&claims)
            .map_err(|err| {
                println!("login err: {}", err);
                AuthenticateError::LoginFailed
            })
    }
}