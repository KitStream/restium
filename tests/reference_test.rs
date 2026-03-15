use std::collections::HashMap;

use restium::reference::{OutputStore, extract_outputs, resolve_references, resolve_string};
use serde_json::json;

fn empty_store() -> OutputStore {
    OutputStore::new()
}

fn store_with(resource: &str, outputs: Vec<(&str, &str)>) -> OutputStore {
    let mut store = OutputStore::new();
    let mut map = HashMap::new();
    for (k, v) in outputs {
        map.insert(k.to_string(), v.to_string());
    }
    store.insert(resource.to_string(), map);
    store
}

// --- extract_outputs tests ---

#[test]
fn extract_single_output_field() {
    let mut store = empty_store();
    let body = json!({"id": "abc123", "name": "test"});
    let mut rules = HashMap::new();
    rules.insert("id".to_string(), "id".to_string());

    extract_outputs(&mut store, "my_resource", &body, &rules).unwrap();

    assert_eq!(store["my_resource"]["id"], "abc123");
}

#[test]
fn extract_multiple_output_fields() {
    let mut store = empty_store();
    let body = json!({"id": "abc123", "api_key": "key456", "status": "active"});
    let mut rules = HashMap::new();
    rules.insert("id".to_string(), "id".to_string());
    rules.insert("key".to_string(), "api_key".to_string());

    extract_outputs(&mut store, "my_resource", &body, &rules).unwrap();

    assert_eq!(store["my_resource"]["id"], "abc123");
    assert_eq!(store["my_resource"]["key"], "key456");
}

#[test]
fn extract_numeric_field() {
    let mut store = empty_store();
    let body = json!({"id": 42});
    let mut rules = HashMap::new();
    rules.insert("id".to_string(), "id".to_string());

    extract_outputs(&mut store, "res", &body, &rules).unwrap();

    assert_eq!(store["res"]["id"], "42");
}

#[test]
fn extract_missing_field_returns_error() {
    let mut store = empty_store();
    let body = json!({"name": "test"});
    let mut rules = HashMap::new();
    rules.insert("id".to_string(), "id".to_string());

    let err = extract_outputs(&mut store, "my_resource", &body, &rules).unwrap_err();
    assert!(
        err.contains("my_resource"),
        "Error should name resource: {err}"
    );
    assert!(
        err.contains("'id' not found"),
        "Error should name missing field: {err}"
    );
}

// --- resolve_string tests ---

#[test]
fn resolve_single_reference_in_string() {
    let store = store_with("resource_b", vec![("id", "abc123")]);
    let result = resolve_string("prefix-${resource_b.output.id}-suffix", &store).unwrap();
    assert_eq!(result, "prefix-abc123-suffix");
}

#[test]
fn resolve_multiple_references_in_string() {
    let mut store = store_with("res_a", vec![("id", "111")]);
    store
        .entry("res_b".to_string())
        .or_default()
        .insert("key".to_string(), "222".to_string());

    let result = resolve_string("${res_a.output.id}/${res_b.output.key}", &store).unwrap();
    assert_eq!(result, "111/222");
}

#[test]
fn string_without_references_passes_through() {
    let store = empty_store();
    let result = resolve_string("no references here", &store).unwrap();
    assert_eq!(result, "no references here");
}

#[test]
fn unresolved_resource_returns_error() {
    let store = empty_store();
    let err = resolve_string("${unknown.output.id}", &store).unwrap_err();
    assert!(
        err.contains("unknown"),
        "Error should name the resource: {err}"
    );
    assert!(
        err.contains("not been processed"),
        "Error should explain the issue: {err}"
    );
}

#[test]
fn missing_output_field_returns_error() {
    let store = store_with("res_b", vec![("id", "abc")]);
    let err = resolve_string("${res_b.output.missing_field}", &store).unwrap_err();
    assert!(
        err.contains("res_b"),
        "Error should name the resource: {err}"
    );
    assert!(
        err.contains("missing_field"),
        "Error should name the field: {err}"
    );
}

// --- resolve_references (JSON value) tests ---

#[test]
fn resolve_references_in_payload() {
    let store = store_with("network", vec![("id", "net-123")]);
    let payload = json!({
        "network_id": "${network.output.id}",
        "name": "my-route"
    });

    let resolved = resolve_references(&payload, &store).unwrap();
    assert_eq!(
        resolved,
        json!({
            "network_id": "net-123",
            "name": "my-route"
        })
    );
}

#[test]
fn resolve_nested_payload_references() {
    let store = store_with("parent", vec![("id", "p-1")]);
    let payload = json!({
        "config": {
            "parent_id": "${parent.output.id}",
            "nested": {
                "ref": "${parent.output.id}"
            }
        }
    });

    let resolved = resolve_references(&payload, &store).unwrap();
    assert_eq!(
        resolved,
        json!({
            "config": {
                "parent_id": "p-1",
                "nested": {
                    "ref": "p-1"
                }
            }
        })
    );
}

#[test]
fn resolve_array_payload_references() {
    let store = store_with("src", vec![("id", "s-1")]);
    let payload = json!({
        "items": ["${src.output.id}", "static"]
    });

    let resolved = resolve_references(&payload, &store).unwrap();
    assert_eq!(
        resolved,
        json!({
            "items": ["s-1", "static"]
        })
    );
}

#[test]
fn non_string_values_pass_through() {
    let store = empty_store();
    let payload = json!({
        "count": 42,
        "active": true,
        "data": null
    });

    let resolved = resolve_references(&payload, &store).unwrap();
    assert_eq!(resolved, payload);
}

#[test]
fn multiple_resources_in_payload() {
    let mut store = store_with("network", vec![("id", "net-1")]);
    store
        .entry("group".to_string())
        .or_default()
        .insert("id".to_string(), "grp-2".to_string());

    let payload = json!({
        "network_id": "${network.output.id}",
        "group_id": "${group.output.id}"
    });

    let resolved = resolve_references(&payload, &store).unwrap();
    assert_eq!(
        resolved,
        json!({
            "network_id": "net-1",
            "group_id": "grp-2"
        })
    );
}
