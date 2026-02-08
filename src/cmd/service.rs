
pub mod auth {
    use axum::{Json, Router, extract::State, http::StatusCode, routing::{Route, post}};
    use crate::cmd::{AppState, payload::{self, LoginResponse, RegisterResponse}};

    pub fn routes(state: AppState) -> Router {
        Router::new()
            .route("/login", post(login))
            .route("/register", post(register))
            .with_state(state)
    }

    async fn login(
        State(state): State<AppState>, 
        Json(req): Json<payload::LoginRequest>,
    ) -> Result<Json<LoginResponse>, StatusCode> {
        let token = state
            .auth_uc
            .login(req.username, req.password)
            .await
            .map_err(|e| StatusCode::from_u16(e.code()).unwrap())?;

        Ok(Json(LoginResponse { data: token, status_code: 200 }))
    } 

    async fn register(
        State(state): State<AppState>, 
        Json(req): Json<payload::RegisterRequest>,
    ) -> Result<Json<RegisterResponse>, StatusCode> {
        state.auth_uc
            .register(req.username, req.password, req.email)
            .await
            .map_err(|e| StatusCode::from_u16(e.code()).unwrap())?;

        Ok(Json(RegisterResponse { status_code: 200 }))
    }    
}