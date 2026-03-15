use std::process::Command;

use restium::logging::{Logger, redact_url};

fn restium_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_restium"))
}

// --- Text mode tests ---

#[test]
fn text_mode_outputs_info_format() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec = dir.path().join("test.yaml");
    std::fs::write(&spec, "global: {}").expect("write spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec.to_str().unwrap()])
        .output()
        .expect("run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("[INFO]"),
        "text mode should include [INFO] prefix, got: {stderr}"
    );
    assert!(
        stderr.contains("Validation passed"),
        "text mode should include message, got: {stderr}"
    );
}

#[test]
fn text_mode_reconcile_info() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec = dir.path().join("test.yaml");
    std::fs::write(&spec, "global: {}").expect("write spec");

    let output = restium_cmd()
        .args(["reconcile", "--spec", spec.to_str().unwrap()])
        .output()
        .expect("run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("[INFO]"),
        "text mode should include [INFO], got: {stderr}"
    );
}

// --- JSON mode tests ---

#[test]
fn json_mode_outputs_valid_json() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec = dir.path().join("test.yaml");
    std::fs::write(&spec, "global: {}").expect("write spec");

    let output = restium_cmd()
        .args(["--json", "validate", "--spec", spec.to_str().unwrap()])
        .output()
        .expect("run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    for line in stderr.lines() {
        let parsed: serde_json::Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("invalid JSON: {e}: {line}"));
        assert_eq!(
            parsed.get("level").and_then(|v| v.as_str()),
            Some("info"),
            "JSON should have level field"
        );
        assert!(
            parsed.get("message").is_some(),
            "JSON should have message field"
        );
    }
}

#[test]
fn json_mode_has_level_and_message() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec = dir.path().join("test.yaml");
    std::fs::write(&spec, "global: {}").expect("write spec");

    let output = restium_cmd()
        .args(["--json", "reconcile", "--spec", spec.to_str().unwrap()])
        .output()
        .expect("run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let line = stderr.lines().next().expect("should have output");
    let parsed: serde_json::Value = serde_json::from_str(line).expect("valid JSON");
    assert_eq!(parsed["level"], "info");
    assert!(
        parsed["message"]
            .as_str()
            .unwrap()
            .contains("Reconciliation")
    );
}

// --- Error output tests ---

#[test]
fn error_output_uses_logger_text_format() {
    let output = restium_cmd()
        .args(["validate", "--spec", "nonexistent.yaml"])
        .output()
        .expect("run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("[ERROR]"),
        "error should use [ERROR] prefix in text mode, got: {stderr}"
    );
}

#[test]
fn error_output_json_mode() {
    let output = restium_cmd()
        .args(["--json", "validate", "--spec", "nonexistent.yaml"])
        .output()
        .expect("run");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let line = stderr.lines().next().expect("should have output");
    let parsed: serde_json::Value = serde_json::from_str(line).expect("valid JSON");
    assert_eq!(parsed["level"], "error");
    assert!(
        parsed["message"]
            .as_str()
            .unwrap()
            .contains("Failed to read spec file")
    );
}

// --- Redaction unit tests (via lib crate) ---

#[test]
fn sensitive_key_authorization_is_redacted_text() {
    let logger = Logger::new(false);
    // We test via format_line helper — Logger writes to stderr.
    // Use format_line directly by testing the output capture approach.
    let line = logger.format_line("info", "test", &[("authorization", "Bearer secret123")]);
    assert!(
        line.contains("[REDACTED]"),
        "authorization value should be redacted, got: {line}"
    );
    assert!(
        !line.contains("secret123"),
        "secret value should not appear, got: {line}"
    );
}

#[test]
fn sensitive_key_token_is_redacted_json() {
    let logger = Logger::new(true);
    let line = logger.format_line("info", "test", &[("token", "abc123")]);
    assert!(
        line.contains("[REDACTED]"),
        "token value should be redacted in JSON, got: {line}"
    );
    assert!(
        !line.contains("abc123"),
        "token value should not appear, got: {line}"
    );
}

#[test]
fn non_sensitive_key_is_not_redacted() {
    let logger = Logger::new(false);
    let line = logger.format_line("info", "test", &[("resource", "my_resource")]);
    assert!(
        line.contains("my_resource"),
        "non-sensitive value should appear, got: {line}"
    );
    assert!(
        !line.contains("[REDACTED]"),
        "non-sensitive key should not be redacted, got: {line}"
    );
}

#[test]
fn case_insensitive_redaction() {
    let logger = Logger::new(false);
    let line = logger.format_line("info", "test", &[("Authorization", "Bearer xyz")]);
    assert!(
        line.contains("[REDACTED]"),
        "case-insensitive match should redact, got: {line}"
    );
}

#[test]
fn partial_key_match_redacts() {
    let logger = Logger::new(false);
    let line = logger.format_line("info", "test", &[("x_api_key", "mykey")]);
    assert!(
        line.contains("[REDACTED]"),
        "partial key match (x_api_key contains api_key) should redact, got: {line}"
    );
}

#[test]
fn password_key_redacted() {
    let logger = Logger::new(true);
    let line = logger.format_line("info", "test", &[("password", "hunter2")]);
    assert!(
        line.contains("[REDACTED]"),
        "password should be redacted, got: {line}"
    );
    assert!(
        !line.contains("hunter2"),
        "password value should not appear, got: {line}"
    );
}

#[test]
fn client_secret_key_redacted() {
    let logger = Logger::new(false);
    let line = logger.format_line("info", "test", &[("client_secret", "s3cr3t")]);
    assert!(
        line.contains("[REDACTED]"),
        "client_secret should be redacted, got: {line}"
    );
}

#[test]
fn warn_level_outputs_correct_prefix() {
    let logger = Logger::new(false);
    let line = logger.format_line("warn", "something is off", &[]);
    assert!(
        line.contains("[WARN]"),
        "warn level should produce [WARN] prefix, got: {line}"
    );
    assert!(
        line.contains("something is off"),
        "warn message should appear, got: {line}"
    );
}

// --- URL redaction tests ---

#[test]
fn url_with_secret_query_param_is_redacted() {
    let result = redact_url("https://api.example.com/oauth/token?client_secret=abc123&scope=read");
    assert!(
        result.contains("client_secret=[REDACTED]"),
        "secret param should be redacted, got: {result}"
    );
    assert!(
        result.contains("scope=read"),
        "non-secret param should be preserved, got: {result}"
    );
}

#[test]
fn url_without_query_params_unchanged() {
    let url = "https://api.example.com/api/networks";
    assert_eq!(redact_url(url), url);
}

#[test]
fn url_with_non_sensitive_query_params_unchanged() {
    let url = "https://api.example.com/api?page=1&limit=50";
    assert_eq!(redact_url(url), url);
}

#[test]
fn url_with_token_query_param_redacted() {
    let result = redact_url("https://api.example.com/api?access_token=xyz789&format=json");
    assert!(
        result.contains("access_token=[REDACTED]"),
        "access_token param should be redacted, got: {result}"
    );
    assert!(
        result.contains("format=json"),
        "non-secret param should be preserved, got: {result}"
    );
}
