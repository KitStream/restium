use serde_json::Value;

/// Compare two JSON values for equality with key-order-independent object comparison.
///
/// - Objects: keys are compared regardless of order (semantic equality).
/// - Arrays: elements are compared in order (order IS significant).
/// - Primitives: standard equality.
pub fn json_equal(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a_map), Value::Object(b_map)) => {
            if a_map.len() != b_map.len() {
                return false;
            }
            a_map
                .iter()
                .all(|(k, v)| b_map.get(k).is_some_and(|bv| json_equal(v, bv)))
        }
        (Value::Array(a_arr), Value::Array(b_arr)) => {
            a_arr.len() == b_arr.len() && a_arr.iter().zip(b_arr).all(|(av, bv)| json_equal(av, bv))
        }
        _ => a == b,
    }
}
