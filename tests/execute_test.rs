use restium::logging::Logger;
use restium::reconcile::ResourceAction;
use restium::reconcile::execute::{ExecuteContext, ExecuteResult, execute_action};
use serde_json::json;

#[test]
fn skip_action_returns_none_and_logs() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);
    let payload = json!({"key": "value"});

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "test_resource",
        endpoint: "https://example.com/api/test",
        method: "POST",
        payload: Some(&payload),
        auth: None,
        logger: &logger,
    };

    let result = execute_action(&ctx, &ResourceAction::Skip);
    assert!(result.is_ok());
    assert!(matches!(result.unwrap(), ExecuteResult::AlreadyOk));
}

#[test]
fn skip_action_json_mode_returns_none() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(true);
    let payload = json!({"key": "value"});

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "my_resource",
        endpoint: "https://example.com/api/test",
        method: "POST",
        payload: Some(&payload),
        auth: None,
        logger: &logger,
    };

    let result = execute_action(&ctx, &ResourceAction::Skip);
    assert!(result.is_ok());
    assert!(matches!(result.unwrap(), ExecuteResult::AlreadyOk));
}

#[test]
fn create_without_payload_returns_error() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "no_payload",
        endpoint: "https://example.com/api/test",
        method: "POST",
        payload: None,
        auth: None,
        logger: &logger,
    };

    let result = execute_action(&ctx, &ResourceAction::Create);
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("no payload"));
}

#[test]
fn update_without_payload_returns_error() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "no_payload",
        endpoint: "https://example.com/api/test",
        method: "PUT",
        payload: None,
        auth: None,
        logger: &logger,
    };

    let result = execute_action(
        &ctx,
        &ResourceAction::Update {
            actual: json!({"old": "value"}),
        },
    );
    assert!(result.is_err());
    assert!(result.unwrap_err().contains("no payload"));
}

#[test]
fn create_to_unreachable_host_returns_actionable_error() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);
    let payload = json!({"key": "value"});

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "test_resource",
        endpoint: "https://192.0.2.1:1/api/test",
        method: "POST",
        payload: Some(&payload),
        auth: None,
        logger: &logger,
    };

    let result = execute_action(&ctx, &ResourceAction::Create);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("test_resource"),
        "Error should name the resource: {err}"
    );
    assert!(
        err.contains("Failed to create"),
        "Error should identify action: {err}"
    );
    assert!(err.contains("POST"), "Error should include method: {err}");
    assert!(
        err.contains("192.0.2.1"),
        "Error should include endpoint: {err}"
    );
}

#[test]
fn error_message_contains_hint_separator() {
    let client = restium::http::HttpClient::new(true, None, None, None).unwrap();
    let logger = Logger::new(false);
    let payload = json!({"key": "value"});

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "auth_test",
        endpoint: "https://192.0.2.1:1/api/test",
        method: "POST",
        payload: Some(&payload),
        auth: None,
        logger: &logger,
    };

    let result = execute_action(&ctx, &ResourceAction::Create);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(err.contains("—"), "Error should have hint separator: {err}");
}

#[test]
fn update_uses_put_when_method_is_post() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);
    let payload = json!({"key": "value"});

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "update_test",
        endpoint: "https://192.0.2.1:1/api/test",
        method: "POST",
        payload: Some(&payload),
        auth: None,
        logger: &logger,
    };

    let result = execute_action(
        &ctx,
        &ResourceAction::Update {
            actual: json!({"key": "old"}),
        },
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("PUT"),
        "Update should use PUT when method is POST: {err}"
    );
}

#[test]
fn delete_to_unreachable_host_returns_actionable_error() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "del_resource",
        endpoint: "https://192.0.2.1:1/api/test/123",
        method: "DELETE",
        payload: None,
        auth: None,
        logger: &logger,
    };

    let result = execute_action(&ctx, &ResourceAction::Delete);
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("del_resource"),
        "Error should name the resource: {err}"
    );
    assert!(
        err.contains("Failed to delete"),
        "Error should identify delete action: {err}"
    );
    assert!(err.contains("DELETE"), "Error should include method: {err}");
    assert!(
        err.contains("192.0.2.1"),
        "Error should include endpoint: {err}"
    );
}

#[test]
fn update_keeps_custom_method() {
    let client = restium::http::HttpClient::new(false, None, None, None).unwrap();
    let logger = Logger::new(false);
    let payload = json!({"key": "value"});

    let ctx = ExecuteContext {
        client: &client,
        resource_name: "patch_test",
        endpoint: "https://192.0.2.1:1/api/test",
        method: "PATCH",
        payload: Some(&payload),
        auth: None,
        logger: &logger,
    };

    let result = execute_action(
        &ctx,
        &ResourceAction::Update {
            actual: json!({"key": "old"}),
        },
    );
    assert!(result.is_err());
    let err = result.unwrap_err();
    assert!(
        err.contains("PATCH"),
        "Update should keep custom method: {err}"
    );
}
