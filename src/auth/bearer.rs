use std::fmt;

use super::{AuthProvider, read_env_credential};

pub struct BearerAuthProvider {
    token: String,
}

impl fmt::Debug for BearerAuthProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BearerAuthProvider")
            .field("token", &"[REDACTED]")
            .finish()
    }
}

impl BearerAuthProvider {
    pub fn new(token_env: &str) -> Result<Self, String> {
        let token = read_env_credential(token_env, "bearer token authentication")?;
        Ok(Self { token })
    }
}

impl AuthProvider for BearerAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        Ok(request.set("Authorization", &format!("Bearer {}", self.token)))
    }
}
