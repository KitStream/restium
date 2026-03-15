use std::fmt;

use super::{AuthProvider, read_env_credential};

enum ApiKeyMode {
    Header(String),
    QueryParam(String),
}

pub struct ApiKeyAuthProvider {
    key: String,
    mode: ApiKeyMode,
}

impl fmt::Debug for ApiKeyAuthProvider {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mode_str = match &self.mode {
            ApiKeyMode::Header(h) => format!("Header({h})"),
            ApiKeyMode::QueryParam(q) => format!("QueryParam({q})"),
        };
        f.debug_struct("ApiKeyAuthProvider")
            .field("key", &"[REDACTED]")
            .field("mode", &mode_str)
            .finish()
    }
}

impl ApiKeyAuthProvider {
    pub fn new(
        key_env: &str,
        header_name: Option<&str>,
        query_param: Option<&str>,
    ) -> Result<Self, String> {
        let key = read_env_credential(key_env, "API key authentication")?;

        let mode = match (header_name, query_param) {
            (Some(""), None) => {
                return Err("API key auth: 'header_name' must not be empty".to_string());
            }
            (Some(h), None) => ApiKeyMode::Header(h.to_string()),
            (None, Some("")) => {
                return Err("API key auth: 'query_param' must not be empty".to_string());
            }
            (None, Some(q)) => ApiKeyMode::QueryParam(q.to_string()),
            (Some(_), Some(_)) => {
                return Err(
                    "API key auth: specify either 'header_name' or 'query_param', not both"
                        .to_string(),
                );
            }
            (None, None) => {
                return Err(
                    "API key auth: one of 'header_name' or 'query_param' must be specified"
                        .to_string(),
                );
            }
        };

        Ok(Self { key, mode })
    }
}

impl AuthProvider for ApiKeyAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        match &self.mode {
            ApiKeyMode::Header(name) => Ok(request.set(name, &self.key)),
            ApiKeyMode::QueryParam(param) => Ok(request.query(param, &self.key)),
        }
    }
}
