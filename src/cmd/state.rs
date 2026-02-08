use std::sync::Arc;

use sqlx::PgPool;

use crate::{auth::auth, infra::db, repository::repository, usecase::usecase::AuthenticateUC};

#[derive(Clone)]
pub struct AppState {
    pub db: PgPool,
    pub token_maker: Arc<dyn auth::TokenMaker>,

    pub host: String,
    pub auth_uc: Arc<AuthenticateUC>,
}

pub async fn init() -> AppState {
    dotenvy::dotenv().ok();

    let db_url = std::env::var("DATABASE_URL")
        .expect("DATABASE_URL must be set");

    let secret = std::env::var("JWT_SECRET")
        .expect("JWT_SECRET must be set");

    let host = std::env::var("HOST")
        .expect("HOST must be set"); 

    let db = db::new_postgres(db_url.as_str()).await.expect("init db failed");
    let token_maker = Arc::new(auth::JwtMaker::new(&secret));
    let auth_uc = Arc::new(AuthenticateUC::new(
        repository::UserRepo::new(db.clone()), 
        token_maker.clone(),
    ));

    AppState{
        db: db,
        token_maker: token_maker,
        host: host,
        auth_uc: auth_uc,
    }
}