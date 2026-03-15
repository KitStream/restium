use restium::config::{GlobalConfig, SpecFile};

fn parse_spec(yaml: &str) -> SpecFile {
    serde_yaml::from_str(yaml).expect("valid YAML")
}

#[test]
fn parse_valid_spec_with_global_and_resources() {
    let spec = parse_spec(
        r#"
global:
  base_url: "https://api.example.com"
  default_headers:
    Content-Type: "application/json"
resources:
  - name: my_resource
    endpoint: /api/things
"#,
    );

    assert_eq!(
        spec.global.base_url.as_deref(),
        Some("https://api.example.com")
    );
    assert_eq!(spec.resources.len(), 1);
    assert_eq!(spec.resources[0].name, "my_resource");
    assert_eq!(spec.resources[0].endpoint, "/api/things");
}

#[test]
fn global_base_url_and_headers_loaded() {
    let spec = parse_spec(
        r#"
global:
  base_url: "https://api.netbird.io"
  default_headers:
    Accept: "application/json"
    X-Custom: "value"
"#,
    );

    assert_eq!(
        spec.global.base_url.as_deref(),
        Some("https://api.netbird.io")
    );
    let headers = spec.global.default_headers.as_ref().unwrap();
    assert_eq!(headers.get("Accept").unwrap(), "application/json");
    assert_eq!(headers.get("X-Custom").unwrap(), "value");
}

#[test]
fn resource_with_all_fields() {
    let spec = parse_spec(
        r#"
resources:
  - name: test_resource
    endpoint: /api/test
    method: PUT
    base_url: "https://custom.api.com"
    headers:
      Authorization: "Bearer test"
    payload:
      key: "value"
    depends_on:
      - other_resource
    read_endpoint: /api/test/123
    outputs:
      id: "id"
      name: "display_name"
    action: delete
"#,
    );

    let r = &spec.resources[0];
    assert_eq!(r.name, "test_resource");
    assert_eq!(r.endpoint, "/api/test");
    assert_eq!(r.method.as_deref(), Some("PUT"));
    assert_eq!(r.base_url.as_deref(), Some("https://custom.api.com"));
    assert!(r.headers.is_some());
    assert!(r.payload.is_some());
    assert_eq!(r.depends_on.as_ref().unwrap(), &["other_resource"]);
    assert_eq!(r.read_endpoint.as_deref(), Some("/api/test/123"));
    assert_eq!(r.outputs.as_ref().unwrap().get("id").unwrap(), "id");
    assert_eq!(r.action.as_deref(), Some("delete"));
}

#[test]
fn resource_inherits_global_base_url() {
    let spec = parse_spec(
        r#"
global:
  base_url: "https://global.api.com"
resources:
  - name: inheriting
    endpoint: /api/things
"#,
    );

    let r = &spec.resources[0];
    assert_eq!(
        r.effective_base_url(&spec.global),
        Some("https://global.api.com")
    );
}

#[test]
fn resource_overrides_global_base_url() {
    let spec = parse_spec(
        r#"
global:
  base_url: "https://global.api.com"
resources:
  - name: overriding
    endpoint: /api/things
    base_url: "https://custom.api.com"
"#,
    );

    let r = &spec.resources[0];
    assert_eq!(
        r.effective_base_url(&spec.global),
        Some("https://custom.api.com")
    );
}

#[test]
fn resource_inherits_global_headers_and_overrides() {
    let spec = parse_spec(
        r#"
global:
  default_headers:
    Accept: "application/json"
    X-Global: "global-value"
resources:
  - name: merging
    endpoint: /api/things
    headers:
      Accept: "text/plain"
      X-Custom: "custom-value"
"#,
    );

    let headers = spec.resources[0].effective_headers(&spec.global);
    assert_eq!(headers.get("Accept").unwrap(), "text/plain");
    assert_eq!(headers.get("X-Global").unwrap(), "global-value");
    assert_eq!(headers.get("X-Custom").unwrap(), "custom-value");
}

#[test]
fn resource_inherits_all_global_headers_when_none_specified() {
    let spec = parse_spec(
        r#"
global:
  default_headers:
    Content-Type: "application/json"
resources:
  - name: inheriting
    endpoint: /api/things
"#,
    );

    let headers = spec.resources[0].effective_headers(&spec.global);
    assert_eq!(headers.get("Content-Type").unwrap(), "application/json");
}

#[test]
fn depends_on_parsed_as_vec() {
    let spec = parse_spec(
        r#"
resources:
  - name: dependent
    endpoint: /api/dep
    depends_on:
      - resource_a
      - resource_b
"#,
    );

    let deps = spec.resources[0].depends_on.as_ref().unwrap();
    assert_eq!(deps, &["resource_a", "resource_b"]);
}

#[test]
fn nested_payload_preserved_through_yaml_to_json() {
    let spec = parse_spec(
        r#"
resources:
  - name: nested
    endpoint: /api/nested
    payload:
      name: "test"
      count: 42
      active: true
      tags:
        - alpha
        - beta
      config:
        nested_key: "nested_value"
        items:
          - id: 1
            label: "first"
          - id: 2
            label: "second"
"#,
    );

    let payload = spec.resources[0].payload.as_ref().unwrap();

    // Verify structure survives round-trip
    assert_eq!(payload["name"], "test");
    assert_eq!(payload["count"], 42);
    assert_eq!(payload["active"], true);
    assert_eq!(payload["tags"][0], "alpha");
    assert_eq!(payload["tags"][1], "beta");
    assert_eq!(payload["config"]["nested_key"], "nested_value");
    assert_eq!(payload["config"]["items"][0]["id"], 1);
    assert_eq!(payload["config"]["items"][1]["label"], "second");

    // Verify JSON serialization preserves structure
    let json = serde_json::to_string(payload).unwrap();
    let reparsed: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(*payload, reparsed);
}

#[test]
fn invalid_yaml_syntax_returns_error() {
    let result: Result<SpecFile, _> = serde_yaml::from_str("{{invalid yaml");
    assert!(result.is_err());
}

#[test]
fn unknown_field_returns_error() {
    let result: Result<SpecFile, _> = serde_yaml::from_str(
        r#"
global:
  base_url: "https://example.com"
  unknown_field: "oops"
"#,
    );
    assert!(result.is_err());
    let err = result.unwrap_err().to_string();
    assert!(
        err.contains("unknown_field") || err.contains("unknown field"),
        "error should mention the unknown field, got: {err}"
    );
}

#[test]
fn missing_required_resource_fields_returns_error() {
    let result: Result<SpecFile, _> = serde_yaml::from_str(
        r#"
resources:
  - endpoint: /api/things
"#,
    );
    assert!(
        result.is_err(),
        "missing 'name' field should cause parse error"
    );
}

#[test]
fn empty_resources_list_is_valid() {
    let spec = parse_spec(
        r#"
global:
  base_url: "https://example.com"
resources: []
"#,
    );
    assert!(spec.resources.is_empty());
}

#[test]
fn default_method_is_post() {
    let spec = parse_spec(
        r#"
resources:
  - name: no_method
    endpoint: /api/things
"#,
    );

    assert_eq!(spec.resources[0].effective_method(), "POST");
}

#[test]
fn explicit_method_overrides_default() {
    let spec = parse_spec(
        r#"
resources:
  - name: with_method
    endpoint: /api/things
    method: DELETE
"#,
    );

    assert_eq!(spec.resources[0].effective_method(), "DELETE");
}

#[test]
fn no_base_url_anywhere_returns_none() {
    let global = GlobalConfig::default();
    let spec = parse_spec(
        r#"
resources:
  - name: no_base
    endpoint: /api/things
"#,
    );

    assert_eq!(spec.resources[0].effective_base_url(&global), None);
}

#[test]
fn spec_file_load_nonexistent_returns_error() {
    let result = SpecFile::load("/tmp/nonexistent_restium_spec_12345.yaml");
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("Failed to read"),
        "should have read error, got: {err}"
    );
}

#[test]
fn spec_file_load_invalid_yaml_returns_error() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("bad.yaml");
    std::fs::write(&path, "{{invalid").expect("write");

    let result = SpecFile::load(path.to_str().unwrap());
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("Failed to parse"),
        "should have parse error, got: {err}"
    );
}

#[test]
fn spec_file_load_valid_yaml() {
    let dir = tempfile::tempdir().expect("temp dir");
    let path = dir.path().join("good.yaml");
    std::fs::write(
        &path,
        r#"
global:
  base_url: "https://test.com"
resources:
  - name: test
    endpoint: /api/test
"#,
    )
    .expect("write");

    let spec = SpecFile::load(path.to_str().unwrap()).expect("should load");
    assert_eq!(spec.resources.len(), 1);
    assert_eq!(spec.global.base_url.as_deref(), Some("https://test.com"));
}

#[test]
fn auth_config_bearer_parsed() {
    let spec = parse_spec(
        r#"
global:
  auth:
    type: bearer
    token_env: MY_TOKEN
resources: []
"#,
    );

    match spec.global.auth {
        Some(restium::config::AuthConfig::Bearer { ref token_env }) => {
            assert_eq!(token_env, "MY_TOKEN");
        }
        other => panic!("expected Bearer auth, got: {other:?}"),
    }
}

#[test]
fn auth_config_basic_parsed() {
    let spec = parse_spec(
        r#"
global:
  auth:
    type: basic
    username_env: USER
    password_env: PASS
resources: []
"#,
    );

    match spec.global.auth {
        Some(restium::config::AuthConfig::Basic {
            ref username_env,
            ref password_env,
        }) => {
            assert_eq!(username_env, "USER");
            assert_eq!(password_env, "PASS");
        }
        other => panic!("expected Basic auth, got: {other:?}"),
    }
}

#[test]
fn resource_with_reference_in_payload() {
    let spec = parse_spec(
        r#"
resources:
  - name: with_ref
    endpoint: /api/routes
    payload:
      network_id: "${netbird_network.output.id}"
      name: "my-route"
"#,
    );

    let payload = spec.resources[0].payload.as_ref().unwrap();
    assert_eq!(payload["network_id"], "${netbird_network.output.id}");
}

#[test]
fn empty_spec_file_is_valid() {
    let spec: SpecFile = serde_yaml::from_str("{}").expect("empty spec");
    assert!(spec.resources.is_empty());
    assert!(spec.global.base_url.is_none());
}

#[test]
fn unknown_field_on_resource_returns_error() {
    let result: Result<SpecFile, _> = serde_yaml::from_str(
        r#"
resources:
  - name: test
    endpoint: /api/test
    typo_field: "oops"
"#,
    );
    assert!(
        result.is_err(),
        "unknown field on resource should cause parse error"
    );
}
