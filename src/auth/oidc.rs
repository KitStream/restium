use std::fmt::Write;

use super::{AuthProvider, read_env_credential};

/// OIDC/OAuth2 client credentials authentication provider.
///
/// Known limitation: the access token is fetched once at construction and never refreshed.
/// Long-running reconciliation runs may encounter 401 errors if the token expires.
pub struct OidcAuthProvider {
    access_token: String,
}

impl std::fmt::Debug for OidcAuthProvider {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OidcAuthProvider")
            .field("access_token", &"[REDACTED]")
            .finish()
    }
}

impl OidcAuthProvider {
    /// Create a new OIDC auth provider by performing a client_credentials token request.
    ///
    /// Uses the provided `agent` so the token endpoint request inherits the same TLS
    /// configuration (custom CA bundle, insecure_tls) as the rest of the application.
    pub fn new(
        agent: &ureq::Agent,
        token_url: &str,
        client_id_env: &str,
        client_secret_env: &str,
        scope: Option<&str>,
    ) -> Result<Self, String> {
        if token_url.is_empty() {
            return Err("OIDC token_url must not be empty".to_string());
        }

        let client_id = read_env_credential(client_id_env, "OIDC authentication")?;
        let client_secret = read_env_credential(client_secret_env, "OIDC authentication")?;

        let mut form_body = format!(
            "grant_type=client_credentials&client_id={}&client_secret={}",
            form_url_encode(&client_id),
            form_url_encode(&client_secret)
        );
        if let Some(s) = scope {
            let _ = write!(form_body, "&scope={}", form_url_encode(s));
        }

        let response = agent
            .post(token_url)
            .set("Content-Type", "application/x-www-form-urlencoded")
            .send_string(&form_body)
            .map_err(|e| {
                // Format a controlled error message that never includes the request body
                // (which contains client_secret). Only expose status code and OAuth error fields.
                match e {
                    ureq::Error::Status(code, resp) => {
                        let oauth_hint = resp
                            .into_string()
                            .ok()
                            .and_then(|body| {
                                let json: serde_json::Value = serde_json::from_str(&body).ok()?;
                                let error = json["error"].as_str()?;
                                let desc = json["error_description"].as_str().unwrap_or("");
                                if desc.is_empty() {
                                    Some(format!(" ({error})"))
                                } else {
                                    Some(format!(" ({error}: {desc})"))
                                }
                            })
                            .unwrap_or_default();
                        format!(
                            "OIDC token request to '{token_url}' failed: HTTP {code}{oauth_hint}"
                        )
                    }
                    ureq::Error::Transport(t) => {
                        format!("OIDC token request to '{token_url}' failed: {}", t.kind())
                    }
                }
            })?;

        let json: serde_json::Value = response
            .into_json()
            .map_err(|e| format!("Failed to parse OIDC token response from '{token_url}': {e}"))?;

        let access_token = json["access_token"]
            .as_str()
            .ok_or_else(|| {
                format!("OIDC token response from '{token_url}' missing 'access_token' field")
            })?
            .to_string();

        Ok(Self { access_token })
    }

    /// Create an OidcAuthProvider with a pre-fetched token (testing only).
    #[doc(hidden)]
    pub fn with_token(token: &str) -> Self {
        Self {
            access_token: token.to_string(),
        }
    }
}

impl AuthProvider for OidcAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        Ok(request.set("Authorization", &format!("Bearer {}", self.access_token)))
    }
}

/// application/x-www-form-urlencoded encoding (RFC 1866).
/// Uses `+` for spaces (not `%20`) per the HTML form encoding standard.
fn form_url_encode(s: &str) -> String {
    let mut encoded = String::with_capacity(s.len());
    for byte in s.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            b' ' => {
                encoded.push('+');
            }
            _ => {
                let _ = write!(encoded, "%{byte:02X}");
            }
        }
    }
    encoded
}
