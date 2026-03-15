use restium::auth::{AuthProvider, MtlsAuthProvider};
use restium::http::HttpClient;

const TEST_CLIENT_PEM: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/test-client.pem"
);
const TEST_CLIENT_KEY: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/fixtures/test-client.key"
);
const TEST_CA_PEM: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fixtures/test-ca.pem");

#[test]
fn default_tls_client_succeeds() {
    let client = HttpClient::new(false, None, None, None);
    assert!(client.is_ok(), "default TLS client should succeed");
}

#[test]
fn insecure_tls_client_succeeds() {
    let client = HttpClient::new(true, None, None, None);
    assert!(client.is_ok(), "insecure TLS client should succeed");
}

#[test]
fn nonexistent_ca_bundle_returns_error() {
    let result = HttpClient::new(
        false,
        Some("/tmp/nonexistent_ca_bundle_restium.pem"),
        None,
        None,
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("Failed to read CA bundle"),
        "should mention CA bundle read failure, got: {err}"
    );
}

#[test]
fn valid_ca_bundle_succeeds() {
    let dir = tempfile::tempdir().expect("temp dir");
    let ca_path = dir.path().join("ca.pem");
    std::fs::write(&ca_path, include_str!("fixtures/test-ca.pem")).expect("write CA");

    let result = HttpClient::new(false, Some(ca_path.to_str().unwrap()), None, None);
    assert!(
        result.is_ok(),
        "valid CA bundle should succeed, got: {:?}",
        result.err()
    );
}

#[test]
fn empty_ca_bundle_returns_error() {
    let dir = tempfile::tempdir().expect("temp dir");
    let ca_path = dir.path().join("empty.pem");
    std::fs::write(&ca_path, "not a certificate").expect("write");

    let result = HttpClient::new(false, Some(ca_path.to_str().unwrap()), None, None);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("no valid certificates"),
        "should mention no valid certs, got: {err}"
    );
}

#[test]
fn insecure_overrides_ca_bundle() {
    let result = HttpClient::new(true, Some("/tmp/nonexistent.pem"), None, None);
    assert!(result.is_ok(), "insecure mode should ignore CA bundle path");
}

// --- mTLS Tests ---

#[test]
fn mtls_with_valid_cert_and_key_succeeds() {
    let result = HttpClient::new(false, None, Some(TEST_CLIENT_PEM), Some(TEST_CLIENT_KEY));
    assert!(
        result.is_ok(),
        "mTLS with valid cert/key should succeed, got: {:?}",
        result.err()
    );
}

#[test]
fn mtls_missing_cert_returns_error() {
    let result = HttpClient::new(
        false,
        None,
        Some("/tmp/nonexistent_cert.pem"),
        Some(TEST_CLIENT_KEY),
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("client certificate"),
        "should mention client certificate, got: {err}"
    );
}

#[test]
fn mtls_missing_key_returns_error() {
    let result = HttpClient::new(
        false,
        None,
        Some(TEST_CLIENT_PEM),
        Some("/tmp/nonexistent_key.pem"),
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("client key"),
        "should mention client key, got: {err}"
    );
}

#[test]
fn mtls_with_ca_bundle_succeeds() {
    let result = HttpClient::new(
        false,
        Some(TEST_CA_PEM),
        Some(TEST_CLIENT_PEM),
        Some(TEST_CLIENT_KEY),
    );
    assert!(
        result.is_ok(),
        "mTLS + CA bundle should succeed, got: {:?}",
        result.err()
    );
}

#[test]
fn mtls_provider_apply_is_noop() {
    let provider = MtlsAuthProvider::new(TEST_CLIENT_PEM, TEST_CLIENT_KEY).expect("should succeed");

    let agent = ureq::agent();
    let request = agent.get("https://example.com");
    let result = provider.apply(request);
    assert!(result.is_ok(), "mTLS apply should be a no-op");
}

#[test]
fn mtls_missing_cert_fails_at_http_client() {
    let result = HttpClient::new(
        false,
        None,
        Some("/tmp/nonexistent.pem"),
        Some(TEST_CLIENT_KEY),
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("Failed to read client certificate"),
        "should mention client certificate read failure, got: {err}"
    );
}

#[test]
fn insecure_tls_with_mtls_is_rejected() {
    let result = HttpClient::new(true, None, Some(TEST_CLIENT_PEM), Some(TEST_CLIENT_KEY));
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("mutually exclusive"),
        "should reject insecure_tls + mTLS, got: {err}"
    );
}
