use std::process::Command;
use std::time::Duration;

fn restium_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_restium"))
}

#[test]
fn help_shows_subcommands() {
    let output = restium_cmd()
        .arg("--help")
        .output()
        .expect("failed to run restium");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("reconcile"),
        "help should list reconcile subcommand"
    );
    assert!(
        stdout.contains("validate"),
        "help should list validate subcommand"
    );
}

#[test]
fn help_shows_global_flags() {
    let output = restium_cmd()
        .arg("--help")
        .output()
        .expect("failed to run restium");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(stdout.contains("--json"), "help should list --json flag");
    assert!(
        stdout.contains("--insecure-tls"),
        "help should list --insecure-tls flag"
    );
}

#[test]
fn validate_missing_spec_exits_2() {
    let output = restium_cmd()
        .args(["validate", "--spec", "nonexistent.yaml"])
        .output()
        .expect("failed to run restium");

    assert_eq!(
        output.status.code(),
        Some(2),
        "missing spec should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to read spec file"),
        "stderr should mention file read failure, got: {stderr}"
    );
}

#[test]
fn reconcile_missing_spec_exits_2() {
    let output = restium_cmd()
        .args(["reconcile", "--spec", "nonexistent.yaml"])
        .output()
        .expect("failed to run restium");

    assert_eq!(
        output.status.code(),
        Some(2),
        "missing spec should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to read spec file"),
        "stderr should mention file read failure, got: {stderr}"
    );
}

#[test]
fn validate_valid_spec_exits_0() {
    let dir = tempfile::tempdir().expect("failed to create temp dir");
    let spec_path = dir.path().join("test.yaml");
    std::fs::write(&spec_path, "global: {}").expect("failed to write temp spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("failed to run restium");

    assert!(
        output.status.success(),
        "valid spec should exit with code 0"
    );
}

#[test]
fn reconcile_valid_spec_exits_0() {
    let dir = tempfile::tempdir().expect("failed to create temp dir");
    let spec_path = dir.path().join("test.yaml");
    std::fs::write(&spec_path, "global: {}").expect("failed to write temp spec");

    let output = restium_cmd()
        .args(["reconcile", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("failed to run restium");

    assert!(
        output.status.success(),
        "valid spec should exit with code 0"
    );
}

#[test]
fn env_var_restium_spec_is_used() {
    let dir = tempfile::tempdir().expect("failed to create temp dir");
    let spec_path = dir.path().join("env-test.yaml");
    std::fs::write(&spec_path, "global: {}").expect("failed to write temp spec");

    let output = restium_cmd()
        .arg("validate")
        .env("RESTIUM_SPEC", spec_path.to_str().unwrap())
        .output()
        .expect("failed to run restium");

    assert!(
        output.status.success(),
        "RESTIUM_SPEC env var should be picked up by validate subcommand"
    );
}

#[test]
fn env_var_restium_json_is_accepted() {
    let dir = tempfile::tempdir().expect("failed to create temp dir");
    let spec_path = dir.path().join("json-test.yaml");
    std::fs::write(&spec_path, "global: {}").expect("failed to write temp spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec_path.to_str().unwrap()])
        .env("RESTIUM_JSON", "true")
        .output()
        .expect("failed to run restium");

    assert!(
        output.status.success(),
        "RESTIUM_JSON=true env var should be accepted without error"
    );
}

#[test]
fn help_shows_spec_flag_in_subcommand() {
    let output = restium_cmd()
        .args(["validate", "--help"])
        .output()
        .expect("failed to run restium");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("--spec"),
        "validate --help should list --spec flag"
    );
}

#[test]
fn validate_proper_spec_logs_resource_count() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("multi.yaml");
    std::fs::write(
        &spec_path,
        r#"
resources:
  - name: res_a
    endpoint: /api/a
  - name: res_b
    endpoint: /api/b
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("resources=2"),
        "should log resource count, got: {stderr}"
    );
}

#[test]
fn validate_invalid_yaml_exits_2() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("bad.yaml");
    std::fs::write(&spec_path, "{{invalid yaml").expect("write spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert_eq!(output.status.code(), Some(2), "invalid YAML should exit 2");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to parse"),
        "should show parse error, got: {stderr}"
    );
}

#[test]
fn validate_json_mode_with_resources() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("json_test.yaml");
    std::fs::write(
        &spec_path,
        r#"
resources:
  - name: r1
    endpoint: /api/r1
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["--json", "validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert!(output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    let line = stderr.lines().next().expect("output");
    let parsed: serde_json::Value = serde_json::from_str(line).expect("valid JSON");
    assert_eq!(parsed["resources"], "1");
}

#[test]
fn validate_broken_reference_exits_2() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("broken_ref.yaml");
    std::fs::write(
        &spec_path,
        r#"
resources:
  - name: my_resource
    endpoint: /api/test
    payload:
      ref_id: "${nonexistent.output.id}"
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert_eq!(
        output.status.code(),
        Some(2),
        "broken ref should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("nonexistent"),
        "should mention the unknown resource, got: {stderr}"
    );
    assert!(
        stderr.contains("my_resource"),
        "should mention the resource containing the ref, got: {stderr}"
    );
}

#[test]
fn validate_circular_dependency_exits_2() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("cycle.yaml");
    std::fs::write(
        &spec_path,
        r#"
resources:
  - name: a
    endpoint: /api/a
    depends_on: [b]
  - name: b
    endpoint: /api/b
    depends_on: [a]
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert_eq!(
        output.status.code(),
        Some(2),
        "cycle should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Circular dependency"),
        "should mention circular dependency, got: {stderr}"
    );
}

#[test]
fn validate_errors_in_json_mode() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("json_err.yaml");
    std::fs::write(
        &spec_path,
        r#"
resources:
  - name: res
    endpoint: /api/res
    depends_on: [ghost]
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["--json", "validate", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert_eq!(output.status.code(), Some(2));
    let stderr = String::from_utf8_lossy(&output.stderr);
    // Each error line should be valid JSON
    for line in stderr.lines() {
        let parsed: serde_json::Value =
            serde_json::from_str(line).unwrap_or_else(|e| panic!("invalid JSON: {e}: {line}"));
        assert_eq!(
            parsed["level"], "error",
            "validation errors should be level error"
        );
    }
}

#[test]
fn validate_empty_spec_exits_2() {
    let output = restium_cmd()
        .args(["validate", "--spec", ""])
        .output()
        .expect("failed to run restium");

    assert_eq!(
        output.status.code(),
        Some(2),
        "empty spec path should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Failed to read spec file"),
        "stderr should mention file read failure for empty path, got: {stderr}"
    );
}

#[test]
fn reconcile_bad_ca_bundle_exits_2() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("ca_test.yaml");
    std::fs::write(
        &spec_path,
        r#"
global:
  ca_bundle: "/tmp/nonexistent_ca_bundle_restium.pem"
resources: []
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["reconcile", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert_eq!(
        output.status.code(),
        Some(2),
        "bad CA bundle should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("CA bundle"),
        "should mention CA bundle, got: {stderr}"
    );
}

#[test]
fn insecure_tls_flag_is_parsed() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("insecure_test.yaml");
    std::fs::write(&spec_path, "resources: []").expect("write spec");

    let output = restium_cmd()
        .args([
            "--insecure-tls",
            "validate",
            "--spec",
            spec_path.to_str().unwrap(),
        ])
        .output()
        .expect("run");

    assert!(
        output.status.success(),
        "--insecure-tls should be accepted without error"
    );
}

#[test]
fn reconcile_broken_spec_exits_2() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("broken.yaml");
    std::fs::write(
        &spec_path,
        r#"
resources:
  - name: a
    endpoint: /api/a
    depends_on: [b]
  - name: b
    endpoint: /api/b
    depends_on: [a]
"#,
    )
    .expect("write spec");

    let output = restium_cmd()
        .args(["reconcile", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert_eq!(
        output.status.code(),
        Some(2),
        "reconcile with invalid spec should exit with code 2"
    );
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Circular dependency"),
        "reconcile should validate spec, got: {stderr}"
    );
}

// --- Sidecar Mode Tests ---

#[test]
fn help_shows_sidecar_flag() {
    let output = restium_cmd()
        .arg("--help")
        .output()
        .expect("failed to run restium");

    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.contains("--sidecar"),
        "help should list --sidecar flag, got: {stdout}"
    );
}

#[test]
fn sidecar_env_var_is_accepted() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("sidecar_env.yaml");
    std::fs::write(&spec_path, "global: {}").expect("write spec");

    let mut child = restium_cmd()
        .args(["reconcile", "--spec", spec_path.to_str().unwrap()])
        .env("RESTIUM_SIDECAR", "true")
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");

    std::thread::sleep(Duration::from_millis(500));

    match child.try_wait().expect("try_wait") {
        None => { /* still running — sidecar via env var works */ }
        Some(status) => panic!("RESTIUM_SIDECAR process exited unexpectedly with {status}"),
    }

    child.kill().expect("kill");
}

#[test]
fn sidecar_mode_keeps_process_alive_on_success() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("sidecar_ok.yaml");
    std::fs::write(&spec_path, "global: {}").expect("write spec");

    let mut child = restium_cmd()
        .args([
            "--sidecar",
            "reconcile",
            "--spec",
            spec_path.to_str().unwrap(),
        ])
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");

    std::thread::sleep(Duration::from_millis(500));

    match child.try_wait().expect("try_wait") {
        None => { /* still running — correct */ }
        Some(status) => panic!("sidecar process exited unexpectedly with {status}"),
    }

    child.kill().expect("kill");
}

#[test]
fn sidecar_mode_keeps_process_alive_on_failure() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("sidecar_fail.yaml");
    // Invalid CA bundle will cause reconcile to fail with exit code 2
    std::fs::write(
        &spec_path,
        r#"
global:
  ca_bundle: "/tmp/nonexistent_ca_restium_sidecar.pem"
resources: []
"#,
    )
    .expect("write spec");

    let mut child = restium_cmd()
        .args([
            "--sidecar",
            "reconcile",
            "--spec",
            spec_path.to_str().unwrap(),
        ])
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");

    std::thread::sleep(Duration::from_millis(500));

    match child.try_wait().expect("try_wait") {
        None => { /* still running despite failure — correct */ }
        Some(status) => {
            panic!("sidecar process should stay alive on failure, but exited with {status}")
        }
    }

    child.kill().expect("kill");
}

#[test]
fn without_sidecar_reconcile_exits_normally() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("no_sidecar.yaml");
    std::fs::write(&spec_path, "global: {}").expect("write spec");

    let output = restium_cmd()
        .args(["reconcile", "--spec", spec_path.to_str().unwrap()])
        .output()
        .expect("run");

    assert!(
        output.status.success(),
        "without --sidecar, reconcile should exit with code 0"
    );
}
