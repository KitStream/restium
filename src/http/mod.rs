use std::sync::Arc;

use crate::auth::AuthProvider;

/// HTTP client wrapper around ureq with configurable TLS.
#[derive(Debug)]
pub struct HttpClient {
    agent: ureq::Agent,
}

impl HttpClient {
    /// Create a new HTTP client.
    ///
    /// - `insecure_tls`: if true, skip TLS certificate verification
    /// - `ca_bundle`: optional path to a PEM CA bundle file
    /// - `client_cert`: optional path to a PEM client certificate (for mTLS)
    /// - `client_key`: optional path to a PEM client private key (for mTLS)
    pub fn new(
        insecure_tls: bool,
        ca_bundle: Option<&str>,
        client_cert: Option<&str>,
        client_key: Option<&str>,
    ) -> Result<Self, String> {
        let builder = if insecure_tls {
            if client_cert.is_some() || client_key.is_some() {
                return Err(
                    "insecure_tls and mTLS client certificates are mutually exclusive: \
                     insecure_tls disables certificate verification, which is incompatible with mTLS"
                        .to_string(),
                );
            }
            let config = rustls::ClientConfig::builder()
                .dangerous()
                .with_custom_certificate_verifier(Arc::new(NoVerifier))
                .with_no_client_auth();
            ureq::AgentBuilder::new().tls_config(Arc::new(config))
        } else {
            let root_store = build_root_store(ca_bundle)?;
            let config = match (client_cert, client_key) {
                (Some(cert_path), Some(key_path)) => {
                    let (certs, key) = load_client_identity(cert_path, key_path)?;
                    rustls::ClientConfig::builder()
                        .with_root_certificates(root_store)
                        .with_client_auth_cert(certs, key)
                        .map_err(|e| format!("Failed to configure mTLS client auth: {e}"))?
                }
                (None, None) => rustls::ClientConfig::builder()
                    .with_root_certificates(root_store)
                    .with_no_client_auth(),
                _ => {
                    return Err(
                        "mTLS requires both client_cert_path and client_key_path".to_string()
                    );
                }
            };
            ureq::AgentBuilder::new().tls_config(Arc::new(config))
        };

        Ok(Self {
            agent: builder.build(),
        })
    }

    /// Access the underlying ureq Agent (e.g. for auth providers that need to make
    /// their own HTTP calls with the same TLS configuration).
    pub fn agent(&self) -> &ureq::Agent {
        &self.agent
    }

    /// Send a GET request.
    pub fn get(
        &self,
        url: &str,
        auth: Option<&dyn AuthProvider>,
    ) -> Result<ureq::Response, String> {
        let mut request = self.agent.get(url);
        if let Some(auth_provider) = auth {
            request = auth_provider.apply(request)?;
        }
        request.call().map_err(|e| format!("GET {url} failed: {e}"))
    }

    /// Send a request with a JSON body.
    pub fn send_json(
        &self,
        method: &str,
        url: &str,
        body: &serde_json::Value,
        auth: Option<&dyn AuthProvider>,
    ) -> Result<ureq::Response, String> {
        let mut request = self.agent.request(method, url);
        if let Some(auth_provider) = auth {
            request = auth_provider.apply(request)?;
        }
        request
            .send_json(body)
            .map_err(|e| format!("{method} {url} failed: {e}"))
    }

    /// Build a request without sending it.
    pub fn request(
        &self,
        method: &str,
        url: &str,
        auth: Option<&dyn AuthProvider>,
    ) -> Result<ureq::Request, String> {
        let mut request = self.agent.request(method, url);
        if let Some(auth_provider) = auth {
            request = auth_provider.apply(request)?;
        }
        Ok(request)
    }
}

/// Build a root certificate store, using either a custom CA bundle or webpki defaults.
fn build_root_store(ca_bundle: Option<&str>) -> Result<rustls::RootCertStore, String> {
    if let Some(ca_path) = ca_bundle {
        let pem_data = std::fs::read(ca_path)
            .map_err(|e| format!("Failed to read CA bundle '{ca_path}': {e}"))?;

        let mut root_store = rustls::RootCertStore::empty();
        for cert in rustls_pemfile::certs(&mut &pem_data[..]) {
            let cert = cert.map_err(|e| {
                format!("Failed to parse certificate in CA bundle '{ca_path}': {e}")
            })?;
            root_store.add(cert).map_err(|e| {
                format!("Failed to add certificate from CA bundle '{ca_path}': {e}")
            })?;
        }

        if root_store.is_empty() {
            return Err(format!(
                "CA bundle '{ca_path}' contains no valid certificates"
            ));
        }

        Ok(root_store)
    } else {
        // Default: use webpki-roots
        let mut root_store = rustls::RootCertStore::empty();
        root_store.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
        Ok(root_store)
    }
}

/// Load client certificate chain and private key from PEM files.
fn load_client_identity(
    cert_path: &str,
    key_path: &str,
) -> Result<
    (
        Vec<rustls::pki_types::CertificateDer<'static>>,
        rustls::pki_types::PrivateKeyDer<'static>,
    ),
    String,
> {
    let cert_data = std::fs::read(cert_path)
        .map_err(|e| format!("Failed to read client certificate '{cert_path}': {e}"))?;
    let certs: Vec<rustls::pki_types::CertificateDer<'static>> =
        rustls_pemfile::certs(&mut &cert_data[..])
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| format!("Failed to parse client certificate '{cert_path}': {e}"))?;

    if certs.is_empty() {
        return Err(format!(
            "Client certificate file '{cert_path}' contains no certificates"
        ));
    }

    let key_data = std::fs::read(key_path)
        .map_err(|e| format!("Failed to read client key '{key_path}': {e}"))?;
    let key = rustls_pemfile::private_key(&mut &key_data[..])
        .map_err(|e| format!("Failed to parse client key '{key_path}': {e}"))?
        .ok_or_else(|| format!("Client key file '{key_path}' contains no private key"))?;

    Ok((certs, key))
}

/// A TLS certificate verifier that accepts any certificate.
/// Used only when `--insecure-tls` is explicitly set.
///
/// SECURITY: This completely disables TLS server certificate verification.
/// All methods unconditionally return success, accepting any certificate chain.
/// This is intentionally dangerous and only enabled via explicit user opt-in.
#[derive(Debug)]
struct NoVerifier;

impl rustls::client::danger::ServerCertVerifier for NoVerifier {
    fn verify_server_cert(
        &self,
        _end_entity: &rustls::pki_types::CertificateDer<'_>,
        _intermediates: &[rustls::pki_types::CertificateDer<'_>],
        _server_name: &rustls::pki_types::ServerName<'_>,
        _ocsp_response: &[u8],
        _now: rustls::pki_types::UnixTime,
    ) -> Result<rustls::client::danger::ServerCertVerified, rustls::Error> {
        Ok(rustls::client::danger::ServerCertVerified::assertion())
    }

    fn verify_tls12_signature(
        &self,
        _message: &[u8],
        _cert: &rustls::pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn verify_tls13_signature(
        &self,
        _message: &[u8],
        _cert: &rustls::pki_types::CertificateDer<'_>,
        _dss: &rustls::DigitallySignedStruct,
    ) -> Result<rustls::client::danger::HandshakeSignatureValid, rustls::Error> {
        Ok(rustls::client::danger::HandshakeSignatureValid::assertion())
    }

    fn supported_verify_schemes(&self) -> Vec<rustls::SignatureScheme> {
        // Cache-friendly: ring's default_provider() is cheap but we avoid
        // re-computing on every TLS handshake by using a static list.
        use std::sync::LazyLock;
        static SCHEMES: LazyLock<Vec<rustls::SignatureScheme>> = LazyLock::new(|| {
            rustls::crypto::ring::default_provider()
                .signature_verification_algorithms
                .supported_schemes()
        });
        SCHEMES.clone()
    }
}
