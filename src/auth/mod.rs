mod api_key;
mod basic;
mod bearer;
mod mtls;
mod oidc;

use crate::config::AuthConfig;

pub use api_key::ApiKeyAuthProvider;
pub use basic::BasicAuthProvider;
pub use bearer::BearerAuthProvider;
pub use mtls::MtlsAuthProvider;
pub use oidc::OidcAuthProvider;

/// Trait for authentication providers that attach credentials to HTTP requests.
pub trait AuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String>;
}

/// Read a required, non-empty environment variable for auth configuration.
fn read_env_credential(env_var: &str, purpose: &str) -> Result<String, String> {
    match std::env::var(env_var) {
        Ok(value) if value.is_empty() => Err(format!(
            "Environment variable '{env_var}' is set but empty — required for {purpose}"
        )),
        Ok(value) => Ok(value),
        Err(std::env::VarError::NotPresent) => Err(format!(
            "Environment variable '{env_var}' is not set — required for {purpose}"
        )),
        Err(std::env::VarError::NotUnicode(_)) => Err(format!(
            "Environment variable '{env_var}' contains non-UTF-8 data — must be a valid string"
        )),
    }
}

/// Create an auth provider from an AuthConfig.
///
/// `agent` is required for OIDC auth (token endpoint uses the same TLS configuration
/// as the rest of the application). Pass `HttpClient::agent()` when available.
pub fn create_auth_provider(
    config: &AuthConfig,
    agent: Option<&ureq::Agent>,
) -> Result<Box<dyn AuthProvider>, String> {
    match config {
        AuthConfig::Bearer { token_env } => Ok(Box::new(BearerAuthProvider::new(token_env)?)),
        AuthConfig::Basic {
            username_env,
            password_env,
        } => Ok(Box::new(BasicAuthProvider::new(
            username_env,
            password_env,
        )?)),
        AuthConfig::ApiKey {
            key_env,
            header_name,
            query_param,
        } => Ok(Box::new(ApiKeyAuthProvider::new(
            key_env,
            header_name.as_deref(),
            query_param.as_deref(),
        )?)),
        AuthConfig::Oidc {
            token_url,
            client_id_env,
            client_secret_env,
            scope,
        } => {
            let oidc_agent = agent.ok_or_else(|| {
                "OIDC authentication requires an HTTP client for token requests".to_string()
            })?;
            Ok(Box::new(OidcAuthProvider::new(
                oidc_agent,
                token_url,
                client_id_env,
                client_secret_env,
                scope.as_deref(),
            )?))
        }
        AuthConfig::Mtls {
            client_cert_path,
            client_key_path,
        } => Ok(Box::new(MtlsAuthProvider::new(
            client_cert_path,
            client_key_path,
        )?)),
    }
}
