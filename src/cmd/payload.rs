use serde::{Deserialize, Serialize};

// Ping payload
#[derive(Deserialize)]
pub struct PingRequest;

#[derive(Serialize)]
pub struct PingResponse {
    pub data: String,
    pub status_code: u16,
}

// Register payload
#[derive(Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub password: String,
    pub email: String,
}

#[derive(Serialize)]
pub struct RegisterResponse {
    pub status_code: u16,
}

// Login payload
#[derive(Deserialize)]
pub struct LoginRequest {
    pub username: String,
    pub password: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub data: String,    
    pub status_code: u16,
}