use restium::config::ResourceSpec;
use restium::graph::DependencyGraph;

fn resource(name: &str, endpoint: &str) -> ResourceSpec {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "endpoint": endpoint
    }))
    .unwrap()
}

fn resource_with_depends(name: &str, endpoint: &str, deps: Vec<&str>) -> ResourceSpec {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "endpoint": endpoint,
        "depends_on": deps
    }))
    .unwrap()
}

fn resource_with_payload(name: &str, endpoint: &str, payload: serde_json::Value) -> ResourceSpec {
    serde_json::from_value(serde_json::json!({
        "name": name,
        "endpoint": endpoint,
        "payload": payload
    }))
    .unwrap()
}

#[test]
fn linear_chain_produces_correct_order() {
    let resources = vec![
        resource_with_depends("c", "/c", vec!["b"]),
        resource_with_depends("b", "/b", vec!["a"]),
        resource("a", "/a"),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_a = order.iter().position(|n| n == "a").unwrap();
    let pos_b = order.iter().position(|n| n == "b").unwrap();
    let pos_c = order.iter().position(|n| n == "c").unwrap();

    assert!(pos_a < pos_b, "a must come before b");
    assert!(pos_b < pos_c, "b must come before c");
}

#[test]
fn implicit_deps_from_payload_references() {
    let resources = vec![
        resource_with_payload(
            "consumer",
            "/consumer",
            serde_json::json!({
                "network_id": "${producer.output.id}"
            }),
        ),
        resource("producer", "/producer"),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_producer = order.iter().position(|n| n == "producer").unwrap();
    let pos_consumer = order.iter().position(|n| n == "consumer").unwrap();

    assert!(
        pos_producer < pos_consumer,
        "producer must come before consumer"
    );
}

#[test]
fn implicit_deps_from_endpoint_references() {
    let resources = vec![
        resource("base_resource", "/base"),
        resource("dependent", "/api/${base_resource.output.id}/items"),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_base = order.iter().position(|n| n == "base_resource").unwrap();
    let pos_dep = order.iter().position(|n| n == "dependent").unwrap();

    assert!(
        pos_base < pos_dep,
        "base_resource must come before dependent"
    );
}

#[test]
fn mixed_explicit_and_implicit_dependencies() {
    let mut r = resource_with_payload("c", "/c", serde_json::json!({ "ref": "${a.output.id}" }));
    r.depends_on = Some(vec!["b".to_string()]);

    let resources = vec![resource("a", "/a"), resource("b", "/b"), r];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_a = order.iter().position(|n| n == "a").unwrap();
    let pos_b = order.iter().position(|n| n == "b").unwrap();
    let pos_c = order.iter().position(|n| n == "c").unwrap();

    assert!(pos_a < pos_c, "a must come before c (implicit ref)");
    assert!(pos_b < pos_c, "b must come before c (explicit depends_on)");
}

#[test]
fn cycle_detection_reports_cycle_path() {
    let resources = vec![
        resource_with_depends("a", "/a", vec!["c"]),
        resource_with_depends("b", "/b", vec!["a"]),
        resource_with_depends("c", "/c", vec!["b"]),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let err = graph.topological_sort().unwrap_err();

    assert!(
        err.starts_with("Circular dependency detected:"),
        "Error should start with cycle prefix, got: {err}"
    );
    assert!(err.contains("a"), "Cycle path should mention 'a': {err}");
    assert!(err.contains("b"), "Cycle path should mention 'b': {err}");
    assert!(err.contains("c"), "Cycle path should mention 'c': {err}");
    assert!(
        err.contains(" -> "),
        "Cycle path should use arrow notation: {err}"
    );
}

#[test]
fn independent_resources_produce_valid_order() {
    let resources = vec![
        resource("x", "/x"),
        resource("y", "/y"),
        resource("z", "/z"),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    assert_eq!(order.len(), 3);
    assert!(order.contains(&"x".to_string()));
    assert!(order.contains(&"y".to_string()));
    assert!(order.contains(&"z".to_string()));
}

#[test]
fn single_resource_trivial_case() {
    let resources = vec![resource("only", "/only")];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    assert_eq!(order, vec!["only"]);
}

#[test]
fn depends_on_nonexistent_resource_returns_error() {
    let resources = vec![resource_with_depends("a", "/a", vec!["nonexistent"])];

    let err = DependencyGraph::build(&resources).unwrap_err();
    assert!(
        err.contains("unknown resource 'nonexistent'"),
        "Should report unknown dependency: {err}"
    );
}

#[test]
fn diamond_dependencies() {
    // A depends on B and C; B and C both depend on D
    let resources = vec![
        resource_with_depends("a", "/a", vec!["b", "c"]),
        resource_with_depends("b", "/b", vec!["d"]),
        resource_with_depends("c", "/c", vec!["d"]),
        resource("d", "/d"),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_a = order.iter().position(|n| n == "a").unwrap();
    let pos_b = order.iter().position(|n| n == "b").unwrap();
    let pos_c = order.iter().position(|n| n == "c").unwrap();
    let pos_d = order.iter().position(|n| n == "d").unwrap();

    assert!(pos_d < pos_b, "d must come before b");
    assert!(pos_d < pos_c, "d must come before c");
    assert!(pos_b < pos_a, "b must come before a");
    assert!(pos_c < pos_a, "c must come before a");
}

#[test]
fn implicit_deps_from_read_endpoint() {
    let mut r = resource("reader", "/read");
    r.read_endpoint = Some("/api/${source.output.id}".to_string());

    let resources = vec![resource("source", "/source"), r];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_source = order.iter().position(|n| n == "source").unwrap();
    let pos_reader = order.iter().position(|n| n == "reader").unwrap();

    assert!(
        pos_source < pos_reader,
        "source must come before reader (read_endpoint ref)"
    );
}

#[test]
fn self_cycle_detected() {
    let resources = vec![resource_with_depends("a", "/a", vec!["a"])];

    let graph = DependencyGraph::build(&resources).unwrap();
    let err = graph.topological_sort().unwrap_err();

    assert!(
        err.starts_with("Circular dependency detected:"),
        "Should detect self-cycle: {err}"
    );
    assert!(err.contains("a"), "Cycle should mention 'a': {err}");
}

#[test]
fn nested_payload_references_extracted() {
    let resources = vec![
        resource_with_payload(
            "consumer",
            "/consumer",
            serde_json::json!({
                "level1": {
                    "level2": {
                        "id": "${deep_source.output.id}"
                    }
                },
                "list": ["${array_source.output.key}"]
            }),
        ),
        resource("deep_source", "/deep"),
        resource("array_source", "/array"),
    ];

    let graph = DependencyGraph::build(&resources).unwrap();
    let order = graph.topological_sort().unwrap();

    let pos_deep = order.iter().position(|n| n == "deep_source").unwrap();
    let pos_array = order.iter().position(|n| n == "array_source").unwrap();
    let pos_consumer = order.iter().position(|n| n == "consumer").unwrap();

    assert!(pos_deep < pos_consumer);
    assert!(pos_array < pos_consumer);
}
