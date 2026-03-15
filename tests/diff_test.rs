use restium::reconcile::diff::json_equal;
use restium::reconcile::{ResourceAction, compute_action};
use serde_json::json;

// --- json_equal tests ---

#[test]
fn equal_objects_same_key_order() {
    let a = json!({"name": "alice", "age": 30});
    let b = json!({"name": "alice", "age": 30});
    assert!(json_equal(&a, &b));
}

#[test]
fn equal_objects_different_key_order() {
    let a = json!({"age": 30, "name": "alice"});
    let b = json!({"name": "alice", "age": 30});
    assert!(json_equal(&a, &b));
}

#[test]
fn different_objects_value_changed() {
    let a = json!({"name": "alice", "age": 30});
    let b = json!({"name": "alice", "age": 31});
    assert!(!json_equal(&a, &b));
}

#[test]
fn different_objects_key_missing() {
    let a = json!({"name": "alice", "age": 30});
    let b = json!({"name": "alice"});
    assert!(!json_equal(&a, &b));
}

#[test]
fn different_objects_extra_key() {
    let a = json!({"name": "alice"});
    let b = json!({"name": "alice", "age": 30});
    assert!(!json_equal(&a, &b));
}

#[test]
fn equal_arrays_same_order() {
    let a = json!([1, 2, 3]);
    let b = json!([1, 2, 3]);
    assert!(json_equal(&a, &b));
}

#[test]
fn different_arrays_different_order() {
    let a = json!([1, 2, 3]);
    let b = json!([3, 2, 1]);
    assert!(!json_equal(&a, &b));
}

#[test]
fn different_arrays_different_length() {
    let a = json!([1, 2]);
    let b = json!([1, 2, 3]);
    assert!(!json_equal(&a, &b));
}

#[test]
fn nested_objects_different_key_order() {
    let a = json!({
        "outer": {"b": 2, "a": 1},
        "name": "test"
    });
    let b = json!({
        "name": "test",
        "outer": {"a": 1, "b": 2}
    });
    assert!(json_equal(&a, &b));
}

#[test]
fn nested_different_values() {
    let a = json!({"outer": {"inner": 1}});
    let b = json!({"outer": {"inner": 2}});
    assert!(!json_equal(&a, &b));
}

#[test]
fn mixed_types_object_vs_array() {
    let a = json!({"key": "value"});
    let b = json!([1, 2, 3]);
    assert!(!json_equal(&a, &b));
}

#[test]
fn null_equality() {
    assert!(json_equal(&json!(null), &json!(null)));
}

#[test]
fn bool_equality() {
    assert!(json_equal(&json!(true), &json!(true)));
    assert!(!json_equal(&json!(true), &json!(false)));
}

#[test]
fn number_equality() {
    assert!(json_equal(&json!(42), &json!(42)));
    assert!(!json_equal(&json!(42), &json!(43)));
    assert!(json_equal(&json!(3.5), &json!(3.5)));
}

#[test]
fn string_equality() {
    assert!(json_equal(&json!("hello"), &json!("hello")));
    assert!(!json_equal(&json!("hello"), &json!("world")));
}

#[test]
fn null_vs_non_null() {
    assert!(!json_equal(&json!(null), &json!(0)));
    assert!(!json_equal(&json!(null), &json!("")));
}

#[test]
fn deeply_nested_mixed_structures() {
    let a = json!({
        "level1": {
            "level2": [
                {"z": 3, "y": 2, "x": 1},
                {"c": true}
            ]
        }
    });
    let b = json!({
        "level1": {
            "level2": [
                {"x": 1, "y": 2, "z": 3},
                {"c": true}
            ]
        }
    });
    assert!(json_equal(&a, &b));
}

// --- compute_action tests ---

#[test]
fn compute_action_create_when_actual_is_none() {
    let desired = json!({"name": "test"});
    let action = compute_action(&desired, None);
    assert_eq!(action, ResourceAction::Create);
}

#[test]
fn compute_action_skip_when_equal() {
    let desired = json!({"name": "test", "value": 42});
    let actual = json!({"value": 42, "name": "test"});
    let action = compute_action(&desired, Some(&actual));
    assert_eq!(action, ResourceAction::Skip);
}

#[test]
fn compute_action_update_when_different() {
    let desired = json!({"name": "test", "value": 42});
    let actual = json!({"name": "test", "value": 99});
    let action = compute_action(&desired, Some(&actual));
    assert!(matches!(action, ResourceAction::Update { .. }));
    if let ResourceAction::Update { actual: val } = action {
        assert_eq!(val, json!({"name": "test", "value": 99}));
    }
}
