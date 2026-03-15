use super::AuthProvider;

/// mTLS authentication provider.
/// The `apply()` method is a no-op because mTLS operates at the TLS layer,
/// not as per-request headers. The cert/key paths are configured on the
/// `HttpClient` (ureq Agent) at construction time via `extract_mtls_paths()`.
#[derive(Debug)]
pub struct MtlsAuthProvider;

impl MtlsAuthProvider {
    pub fn new(_client_cert_path: &str, _client_key_path: &str) -> Result<Self, String> {
        // File validation is deferred to HttpClient::new() which reads and parses
        // the cert/key files. mTLS paths are extracted from AuthConfig directly
        // by extract_mtls_paths() in main.rs.
        Ok(Self)
    }
}

impl AuthProvider for MtlsAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        // mTLS is configured at the TLS layer (on the ureq Agent), not per-request
        Ok(request)
    }
}
