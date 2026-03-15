use std::fmt;

use base64::Engine;

use super::{AuthProvider, read_env_credential};

pub struct BasicAuthProvider {
    encoded: String,
}

impl fmt::Debug for BasicAuthProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("BasicAuthProvider")
            .field("encoded", &"[REDACTED]")
            .finish()
    }
}

impl BasicAuthProvider {
    pub fn new(username_env: &str, password_env: &str) -> Result<Self, String> {
        let username = read_env_credential(username_env, "basic authentication")?;
        let password = read_env_credential(password_env, "basic authentication")?;
        let encoded =
            base64::engine::general_purpose::STANDARD.encode(format!("{username}:{password}"));
        Ok(Self { encoded })
    }
}

impl AuthProvider for BasicAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        Ok(request.set("Authorization", &format!("Basic {}", self.encoded)))
    }
}
