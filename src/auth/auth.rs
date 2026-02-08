use jsonwebtoken::{EncodingKey, Header, encode, errors::Error};
use serde::{Deserialize, Serialize};


#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String, // user id
    pub exp: usize, // expire (unix timestramp)
}

pub trait TokenMaker: Send + Sync {
    fn create(&self, claims: &Claims) -> Result<String, Error>;
}

pub struct JwtMaker {
    secret: String,
} 

impl JwtMaker {
    pub fn new(secret: &str) -> Self {
        JwtMaker { secret: secret.to_string() }
    }
}

impl TokenMaker for JwtMaker {
    fn create(&self, claims: &Claims) -> Result<String, Error> {
        encode(
            &Header::default(), 
            claims, 
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
    }
}
