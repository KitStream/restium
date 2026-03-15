use base64::Engine;

use restium::auth::{
    ApiKeyAuthProvider, AuthProvider, BasicAuthProvider, BearerAuthProvider, OidcAuthProvider,
    create_auth_provider,
};
use restium::config::AuthConfig;

#[test]
fn bearer_provider_reads_env_var() {
    unsafe { std::env::set_var("TEST_BEARER_1", "my-secret-token") };
    let provider = BearerAuthProvider::new("TEST_BEARER_1").expect("should succeed");

    let agent = ureq::agent();
    let request = agent.get("https://example.com/api");
    let request = provider.apply(request).expect("apply should succeed");

    // Verify the Authorization header was set
    assert_eq!(
        request.header("Authorization"),
        Some("Bearer my-secret-token")
    );
    unsafe { std::env::remove_var("TEST_BEARER_1") };
}

#[test]
fn bearer_provider_fails_when_env_var_missing() {
    unsafe { std::env::remove_var("TEST_BEARER_MISSING") };
    let result = BearerAuthProvider::new("TEST_BEARER_MISSING");
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("TEST_BEARER_MISSING"),
        "should mention the env var name, got: {err}"
    );
    assert!(err.contains("not set"), "should say not set, got: {err}");
}

#[test]
fn basic_provider_reads_env_vars_and_encodes() {
    unsafe {
        std::env::set_var("TEST_BASIC_USER_1", "admin");
        std::env::set_var("TEST_BASIC_PASS_1", "secret123");
    }
    let provider =
        BasicAuthProvider::new("TEST_BASIC_USER_1", "TEST_BASIC_PASS_1").expect("should succeed");

    let agent = ureq::agent();
    let request = agent.get("https://example.com/api");
    let request = provider.apply(request).expect("apply should succeed");

    let expected = base64::engine::general_purpose::STANDARD.encode("admin:secret123");
    assert_eq!(
        request.header("Authorization"),
        Some(format!("Basic {expected}").as_str())
    );

    unsafe {
        std::env::remove_var("TEST_BASIC_USER_1");
        std::env::remove_var("TEST_BASIC_PASS_1");
    }
}

#[test]
fn basic_provider_fails_when_username_env_missing() {
    unsafe {
        std::env::remove_var("TEST_BASIC_USER_MISSING");
        std::env::set_var("TEST_BASIC_PASS_2", "pass");
    }
    let result = BasicAuthProvider::new("TEST_BASIC_USER_MISSING", "TEST_BASIC_PASS_2");
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("TEST_BASIC_USER_MISSING"),
        "should mention the env var, got: {err}"
    );
    unsafe { std::env::remove_var("TEST_BASIC_PASS_2") };
}

#[test]
fn basic_provider_fails_when_password_env_missing() {
    unsafe {
        std::env::set_var("TEST_BASIC_USER_3", "user");
        std::env::remove_var("TEST_BASIC_PASS_MISSING");
    }
    let result = BasicAuthProvider::new("TEST_BASIC_USER_3", "TEST_BASIC_PASS_MISSING");
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("TEST_BASIC_PASS_MISSING"),
        "should mention the env var, got: {err}"
    );
    unsafe { std::env::remove_var("TEST_BASIC_USER_3") };
}

#[test]
fn basic_encoding_is_correct() {
    unsafe {
        std::env::set_var("TEST_BASIC_USER_4", "user");
        std::env::set_var("TEST_BASIC_PASS_4", "pass");
    }
    let provider =
        BasicAuthProvider::new("TEST_BASIC_USER_4", "TEST_BASIC_PASS_4").expect("should succeed");

    let agent = ureq::agent();
    let request = agent.get("https://example.com");
    let request = provider.apply(request).expect("apply");

    // "user:pass" base64 = "dXNlcjpwYXNz"
    assert_eq!(request.header("Authorization"), Some("Basic dXNlcjpwYXNz"));

    unsafe {
        std::env::remove_var("TEST_BASIC_USER_4");
        std::env::remove_var("TEST_BASIC_PASS_4");
    }
}

#[test]
fn create_auth_provider_bearer() {
    unsafe { std::env::set_var("TEST_FACTORY_BEARER", "token123") };
    let config = AuthConfig::Bearer {
        token_env: "TEST_FACTORY_BEARER".to_string(),
    };
    let provider = create_auth_provider(&config, None);
    assert!(provider.is_ok(), "should create bearer provider");
    unsafe { std::env::remove_var("TEST_FACTORY_BEARER") };
}

#[test]
fn create_auth_provider_basic() {
    unsafe {
        std::env::set_var("TEST_FACTORY_USER", "u");
        std::env::set_var("TEST_FACTORY_PASS", "p");
    }
    let config = AuthConfig::Basic {
        username_env: "TEST_FACTORY_USER".to_string(),
        password_env: "TEST_FACTORY_PASS".to_string(),
    };
    let provider = create_auth_provider(&config, None);
    assert!(provider.is_ok(), "should create basic provider");
    unsafe {
        std::env::remove_var("TEST_FACTORY_USER");
        std::env::remove_var("TEST_FACTORY_PASS");
    }
}

#[test]
fn api_key_header_mode_sets_header() {
    unsafe { std::env::set_var("TEST_APIKEY_1", "my-api-key-value") };
    let provider =
        ApiKeyAuthProvider::new("TEST_APIKEY_1", Some("X-API-Key"), None).expect("should succeed");

    let agent = ureq::agent();
    let request = agent.get("https://example.com/api");
    let request = provider.apply(request).expect("apply");

    assert_eq!(request.header("X-API-Key"), Some("my-api-key-value"));
    unsafe { std::env::remove_var("TEST_APIKEY_1") };
}

#[test]
fn api_key_query_param_mode() {
    unsafe { std::env::set_var("TEST_APIKEY_2", "qp-key-value") };
    let provider =
        ApiKeyAuthProvider::new("TEST_APIKEY_2", None, Some("api_key")).expect("should succeed");

    let agent = ureq::agent();
    let request = agent.get("https://example.com/api");
    let request = provider.apply(request).expect("apply");

    // ureq's query() appends to the URL — verify via request URL
    let url = request.url().to_string();
    assert!(
        url.contains("api_key=qp-key-value"),
        "URL should contain query param, got: {url}"
    );
    unsafe { std::env::remove_var("TEST_APIKEY_2") };
}

#[test]
fn api_key_missing_env_var_fails() {
    unsafe { std::env::remove_var("TEST_APIKEY_MISSING") };
    let result = ApiKeyAuthProvider::new("TEST_APIKEY_MISSING", Some("X-Key"), None);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("TEST_APIKEY_MISSING"),
        "should mention env var, got: {err}"
    );
}

#[test]
fn api_key_neither_header_nor_query_fails() {
    unsafe { std::env::set_var("TEST_APIKEY_3", "val") };
    let result = ApiKeyAuthProvider::new("TEST_APIKEY_3", None, None);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("must be specified"),
        "should say one must be specified, got: {err}"
    );
    unsafe { std::env::remove_var("TEST_APIKEY_3") };
}

#[test]
fn api_key_both_header_and_query_fails() {
    unsafe { std::env::set_var("TEST_APIKEY_4", "val") };
    let result = ApiKeyAuthProvider::new("TEST_APIKEY_4", Some("H"), Some("q"));
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("not both"), "should say not both, got: {err}");
    unsafe { std::env::remove_var("TEST_APIKEY_4") };
}

#[test]
fn create_auth_provider_api_key() {
    unsafe { std::env::set_var("TEST_FACTORY_APIKEY", "k") };
    let config = AuthConfig::ApiKey {
        key_env: "TEST_FACTORY_APIKEY".to_string(),
        header_name: Some("X-Key".to_string()),
        query_param: None,
    };
    let provider = create_auth_provider(&config, None);
    assert!(provider.is_ok(), "should create api key provider");
    unsafe { std::env::remove_var("TEST_FACTORY_APIKEY") };
}

// --- OIDC Auth Provider Tests ---

#[test]
fn oidc_missing_client_id_env_fails() {
    unsafe {
        std::env::remove_var("TEST_OIDC_CID_MISSING");
        std::env::set_var("TEST_OIDC_CS_1", "secret");
    }
    let agent = ureq::agent();
    let result = OidcAuthProvider::new(
        &agent,
        "https://auth.example.com/token",
        "TEST_OIDC_CID_MISSING",
        "TEST_OIDC_CS_1",
        None,
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("TEST_OIDC_CID_MISSING"),
        "should mention env var, got: {err}"
    );
    assert!(err.contains("not set"), "should say not set, got: {err}");
    unsafe { std::env::remove_var("TEST_OIDC_CS_1") };
}

#[test]
fn oidc_missing_client_secret_env_fails() {
    unsafe {
        std::env::set_var("TEST_OIDC_CID_2", "client-id");
        std::env::remove_var("TEST_OIDC_CS_MISSING");
    }
    let agent = ureq::agent();
    let result = OidcAuthProvider::new(
        &agent,
        "https://auth.example.com/token",
        "TEST_OIDC_CID_2",
        "TEST_OIDC_CS_MISSING",
        None,
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("TEST_OIDC_CS_MISSING"),
        "should mention env var, got: {err}"
    );
    unsafe { std::env::remove_var("TEST_OIDC_CID_2") };
}

#[test]
fn oidc_apply_sets_bearer_header() {
    let provider = OidcAuthProvider::with_token("test-access-token");

    let agent = ureq::agent();
    let request = agent.get("https://api.example.com/resource");
    let request = provider.apply(request).expect("apply");

    assert_eq!(
        request.header("Authorization"),
        Some("Bearer test-access-token")
    );
}
