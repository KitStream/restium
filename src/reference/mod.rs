use std::collections::HashMap;

use serde_json::Value;

/// Maps resource_name → (field_name → extracted_value).
pub type OutputStore = HashMap<String, HashMap<String, String>>;

/// Extract output fields from an API response body and store them.
///
/// `output_rules` maps output_key → json_field_path (currently top-level fields only).
pub fn extract_outputs(
    store: &mut OutputStore,
    resource_name: &str,
    response_body: &Value,
    output_rules: &HashMap<String, String>,
) -> Result<(), String> {
    let mut outputs = HashMap::new();

    for (output_key, json_field) in output_rules {
        let value = response_body.get(json_field).ok_or_else(|| {
            format!(
                "Resource '{resource_name}': output field '{json_field}' not found in API response"
            )
        })?;

        let string_value = match value {
            Value::String(s) => s.clone(),
            Value::Number(n) => n.to_string(),
            Value::Bool(b) => b.to_string(),
            Value::Null => "null".to_string(),
            other => other.to_string(),
        };

        outputs.insert(output_key.clone(), string_value);
    }

    store.insert(resource_name.to_string(), outputs);
    Ok(())
}

/// Resolve all `${resource.output.field}` references in a JSON value.
///
/// Recursively walks the value tree and substitutes references in strings.
pub fn resolve_references(value: &Value, outputs: &OutputStore) -> Result<Value, String> {
    match value {
        Value::String(s) => {
            let resolved = resolve_string(s, outputs)?;
            Ok(Value::String(resolved))
        }
        Value::Object(map) => {
            let mut result = serde_json::Map::new();
            for (k, v) in map {
                result.insert(k.clone(), resolve_references(v, outputs)?);
            }
            Ok(Value::Object(result))
        }
        Value::Array(arr) => {
            let result: Result<Vec<Value>, String> =
                arr.iter().map(|v| resolve_references(v, outputs)).collect();
            Ok(Value::Array(result?))
        }
        other => Ok(other.clone()),
    }
}

/// Resolve `${resource.output.field}` references in a string.
pub fn resolve_string(s: &str, outputs: &OutputStore) -> Result<String, String> {
    let mut result = String::with_capacity(s.len());
    let mut search_from = 0;

    while let Some(start) = s[search_from..].find("${") {
        let abs_start = search_from + start;
        result.push_str(&s[search_from..abs_start]);

        if let Some(end) = s[abs_start..].find('}') {
            let abs_end = abs_start + end;
            let inner = &s[abs_start + 2..abs_end];

            if let Some((resource_name, field_name)) = parse_reference(inner) {
                let resource_outputs = outputs.get(resource_name).ok_or_else(|| {
                    format!(
                        "Cannot resolve reference '${{{inner}}}': resource '{resource_name}' has not been processed yet"
                    )
                })?;

                let value = resource_outputs.get(field_name).ok_or_else(|| {
                    format!(
                        "Cannot resolve reference '${{{inner}}}': resource '{resource_name}' has no output field '{field_name}'"
                    )
                })?;

                result.push_str(value);
            } else {
                // Not a valid reference pattern, keep as-is
                result.push_str(&s[abs_start..=abs_end]);
            }

            search_from = abs_end + 1;
        } else {
            // No closing brace, keep remainder as-is
            result.push_str(&s[abs_start..]);
            return Ok(result);
        }
    }

    result.push_str(&s[search_from..]);
    Ok(result)
}

/// Parse `resource_name.output.field_name` from the inner part of `${...}`.
fn parse_reference(inner: &str) -> Option<(&str, &str)> {
    let (resource_name, rest) = inner.split_once(".output.")?;
    if resource_name.is_empty() || rest.is_empty() {
        return None;
    }
    Some((resource_name, rest))
}
