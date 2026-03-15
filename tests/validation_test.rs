use restium::config::{SpecFile, validate_spec};

fn parse_and_validate(yaml: &str) -> Vec<String> {
    let spec: SpecFile = serde_yaml::from_str(yaml).expect("valid YAML");
    validate_spec(&spec)
}

#[test]
fn valid_spec_returns_no_errors() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: resource_a
    endpoint: /api/a
  - name: resource_b
    endpoint: /api/b
    depends_on:
      - resource_a
"#,
    );
    assert!(
        errors.is_empty(),
        "valid spec should have no errors: {errors:?}"
    );
}

#[test]
fn duplicate_resource_names_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: my_resource
    endpoint: /api/a
  - name: my_resource
    endpoint: /api/b
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("Duplicate resource name: 'my_resource'"),
        "got: {}",
        errors[0]
    );
}

#[test]
fn reference_to_nonexistent_resource_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: resource_a
    endpoint: /api/a
    payload:
      ref_id: "${nonexistent.output.id}"
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("references unknown resource 'nonexistent'"),
        "got: {}",
        errors[0]
    );
    assert!(
        errors[0].contains("resource_a"),
        "should mention the resource containing the ref, got: {}",
        errors[0]
    );
}

#[test]
fn depends_on_nonexistent_resource_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: resource_a
    endpoint: /api/a
    depends_on:
      - does_not_exist
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("depends on unknown resource 'does_not_exist'"),
        "got: {}",
        errors[0]
    );
}

#[test]
fn circular_dependency_two_nodes_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: /api/a
    depends_on:
      - b
  - name: b
    endpoint: /api/b
    depends_on:
      - a
"#,
    );
    let cycle_errors: Vec<&String> = errors
        .iter()
        .filter(|e| e.contains("Circular dependency"))
        .collect();
    assert!(
        !cycle_errors.is_empty(),
        "should detect cycle, got: {errors:?}"
    );
    let err = &cycle_errors[0];
    assert!(err.contains("->"), "should show cycle path, got: {err}");
}

#[test]
fn circular_dependency_three_nodes_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: /api/a
    depends_on:
      - b
  - name: b
    endpoint: /api/b
    depends_on:
      - c
  - name: c
    endpoint: /api/c
    depends_on:
      - a
"#,
    );
    let cycle_errors: Vec<&String> = errors
        .iter()
        .filter(|e| e.contains("Circular dependency"))
        .collect();
    assert!(
        !cycle_errors.is_empty(),
        "should detect cycle, got: {errors:?}"
    );
}

#[test]
fn self_dependency_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: self_ref
    endpoint: /api/self
    depends_on:
      - self_ref
"#,
    );
    let cycle_errors: Vec<&String> = errors
        .iter()
        .filter(|e| e.contains("Circular dependency"))
        .collect();
    assert!(
        !cycle_errors.is_empty(),
        "self-dependency should be detected as cycle, got: {errors:?}"
    );
}

#[test]
fn multiple_errors_collected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: dup
    endpoint: /api/a
  - name: dup
    endpoint: /api/b
  - name: broken_ref
    endpoint: /api/c
    payload:
      id: "${ghost.output.id}"
"#,
    );
    assert!(
        errors.len() >= 2,
        "should have at least 2 errors (dup + broken ref), got: {errors:?}"
    );
    assert!(errors.iter().any(|e| e.contains("Duplicate")));
    assert!(
        errors
            .iter()
            .any(|e| e.contains("unknown resource 'ghost'"))
    );
}

#[test]
fn payload_references_are_scanned() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: /api/a
    payload:
      nested:
        deep:
          ref: "${missing.output.value}"
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(errors[0].contains("missing"), "got: {}", errors[0]);
}

#[test]
fn valid_references_pass() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: network
    endpoint: /api/networks
    outputs:
      id: "id"
  - name: route
    endpoint: /api/routes
    payload:
      network_id: "${network.output.id}"
    depends_on:
      - network
"#,
    );
    assert!(errors.is_empty(), "valid refs should pass, got: {errors:?}");
}

#[test]
fn complex_dependency_chain_without_cycles_passes() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: /api/a
  - name: b
    endpoint: /api/b
    depends_on: [a]
  - name: c
    endpoint: /api/c
    depends_on: [a, b]
  - name: d
    endpoint: /api/d
    depends_on: [c]
"#,
    );
    assert!(errors.is_empty(), "no cycles should be found: {errors:?}");
}

#[test]
fn implicit_reference_creates_dependency_for_cycle_check() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: /api/a
    payload:
      b_id: "${b.output.id}"
  - name: b
    endpoint: /api/b
    payload:
      a_id: "${a.output.id}"
"#,
    );
    let cycle_errors: Vec<&String> = errors
        .iter()
        .filter(|e| e.contains("Circular dependency"))
        .collect();
    assert!(
        !cycle_errors.is_empty(),
        "implicit ref cycle should be detected, got: {errors:?}"
    );
}

#[test]
fn read_endpoint_references_validated() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: /api/a
    read_endpoint: "/api/a/${nonexistent.output.id}"
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("nonexistent"),
        "read_endpoint refs should be validated, got: {}",
        errors[0]
    );
}

#[test]
fn empty_spec_is_valid() {
    let errors = parse_and_validate("{}");
    assert!(errors.is_empty());
}

#[test]
fn endpoint_references_are_validated() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: a
    endpoint: "/api/${missing.output.id}/details"
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("unknown resource 'missing'"),
        "endpoint refs should be validated, got: {}",
        errors[0]
    );
}

#[test]
fn invalid_action_value_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: bad_action
    endpoint: /api/bad
    action: upsert
"#,
    );
    assert_eq!(errors.len(), 1);
    assert!(
        errors[0].contains("invalid action 'upsert'"),
        "should detect invalid action, got: {}",
        errors[0]
    );
}

#[test]
fn delete_action_is_valid() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: cleanup
    endpoint: /api/cleanup
    action: delete
"#,
    );
    assert!(
        errors.is_empty(),
        "action: delete should be valid, got: {errors:?}"
    );
}

#[test]
fn self_reference_in_payload_detected() {
    let errors = parse_and_validate(
        r#"
resources:
  - name: self_ref
    endpoint: /api/self
    payload:
      id: "${self_ref.output.id}"
"#,
    );
    let cycle_errors: Vec<&String> = errors
        .iter()
        .filter(|e| e.contains("Circular dependency"))
        .collect();
    assert!(
        !cycle_errors.is_empty(),
        "self-reference in payload should be detected as cycle, got: {errors:?}"
    );
}
