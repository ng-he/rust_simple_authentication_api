use axum::{Json, Router, http::{self, StatusCode}, routing::{get, post}};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::cmd::{payload::{self, PingResponse}, service, state};


pub async fn run() {
    let state = state::init().await;

    tracing_subscriber::registry()
        .with(tracing_subscriber::fmt::layer())
        .init();

    let app = Router::new()
        .route("/ping", get(ping))
        .nest("/authenticate", service::auth::routes(state.clone()))
        .layer(tower_http::trace::TraceLayer::new_for_http());

    let listener = tokio::net::TcpListener::bind(state.host.clone())
        .await
        .unwrap();

    println!(" - server running");
    axum::serve(listener, app).await.unwrap();
}

async fn ping() -> Result<Json<payload::PingResponse>, StatusCode> {
    Ok(Json(payload::PingResponse { data: "pong".into(), status_code: 200}))
}
