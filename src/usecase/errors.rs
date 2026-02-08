
pub enum AuthenticateError {
    LoginFailed,
    RegisterFailed,
    HashPasswordFailed,
}

impl AuthenticateError {
    pub fn code(&self) -> u16 {
        match self {
            Self::LoginFailed => 400,
            Self::RegisterFailed => 500,
            Self::HashPasswordFailed => 500,
        }
    }

    pub fn message(&self) -> &'static str {
        match self {
            Self::LoginFailed => "username or password wrong",
            Self::RegisterFailed => "register failed for some reason",
            Self::HashPasswordFailed => "hash password failed",
        } 
    }
}