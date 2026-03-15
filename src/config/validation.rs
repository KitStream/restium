use std::collections::HashSet;

use super::SpecFile;
use crate::graph::DependencyGraph;

/// Validate a spec file and return all errors found.
/// Returns an empty vec if the spec is valid.
pub fn validate_spec(spec: &SpecFile) -> Vec<String> {
    let mut errors = Vec::new();

    let resource_names: HashSet<&str> = spec.resources.iter().map(|r| r.name.as_str()).collect();

    check_duplicate_names(spec, &mut errors);
    check_action_values(spec, &mut errors);
    check_depends_on(spec, &resource_names, &mut errors);
    check_references(spec, &resource_names, &mut errors);
    check_cycles_via_graph(spec, &mut errors);

    errors
}

fn check_duplicate_names(spec: &SpecFile, errors: &mut Vec<String>) {
    let mut seen = HashSet::new();
    for resource in &spec.resources {
        if !seen.insert(&resource.name) {
            errors.push(format!("Duplicate resource name: '{}'", resource.name));
        }
    }
}

fn check_action_values(spec: &SpecFile, errors: &mut Vec<String>) {
    for resource in &spec.resources {
        if let Some(ref action) = resource.action
            && action != "delete"
        {
            errors.push(format!(
                "Resource '{}' has invalid action '{action}' — only 'delete' is supported",
                resource.name
            ));
        }
    }
}

fn check_depends_on(spec: &SpecFile, known: &HashSet<&str>, errors: &mut Vec<String>) {
    for resource in &spec.resources {
        if let Some(ref deps) = resource.depends_on {
            for dep in deps {
                if !known.contains(dep.as_str()) {
                    errors.push(format!(
                        "Resource '{}' depends on unknown resource '{dep}'",
                        resource.name
                    ));
                }
            }
        }
    }
}

fn check_references(spec: &SpecFile, known: &HashSet<&str>, errors: &mut Vec<String>) {
    for resource in &spec.resources {
        let mut refs = Vec::new();

        extract_refs_from_string(&resource.endpoint, &mut refs);

        if let Some(ref payload) = resource.payload {
            extract_references_from_value(payload, &mut refs);
        }

        if let Some(ref read_ep) = resource.read_endpoint {
            extract_refs_from_string(read_ep, &mut refs);
        }

        for (ref_name, ref_expr) in &refs {
            if !known.contains(ref_name.as_str()) {
                errors.push(format!(
                    "Resource '{}' references unknown resource '{ref_name}' via '{ref_expr}'",
                    resource.name
                ));
            }
        }
    }
}

/// Extract `${resource_name.output.field}` references from a JSON value recursively.
pub fn extract_references_from_value(value: &serde_json::Value, out: &mut Vec<(String, String)>) {
    match value {
        serde_json::Value::String(s) => extract_refs_from_string(s, out),
        serde_json::Value::Object(map) => {
            for v in map.values() {
                extract_references_from_value(v, out);
            }
        }
        serde_json::Value::Array(arr) => {
            for v in arr {
                extract_references_from_value(v, out);
            }
        }
        _ => {}
    }
}

/// Extract reference patterns `${name.output.field}` from a string.
/// Returns (resource_name, full_expression) pairs.
pub fn extract_refs_from_string(s: &str, out: &mut Vec<(String, String)>) {
    let mut search_from = 0;
    while let Some(start) = s[search_from..].find("${") {
        let abs_start = search_from + start;
        if let Some(end) = s[abs_start..].find('}') {
            let abs_end = abs_start + end;
            let inner = &s[abs_start + 2..abs_end];
            let full_expr = format!("${{{inner}}}");

            if let Some(resource_name) = inner.split(".output.").next()
                && inner.contains(".output.")
                && !resource_name.is_empty()
            {
                out.push((resource_name.to_string(), full_expr));
            }

            search_from = abs_end + 1;
        } else {
            break;
        }
    }
}

fn check_cycles_via_graph(spec: &SpecFile, errors: &mut Vec<String>) {
    match DependencyGraph::build(&spec.resources) {
        Ok(graph) => {
            if let Err(cycle_err) = graph.topological_sort() {
                errors.push(cycle_err);
            }
        }
        Err(_) => {
            // build() errors (unknown deps) are already reported by check_depends_on
        }
    }
}
