use crate::auth::AuthProvider;
use crate::http::HttpClient;
use crate::logging::Logger;
use crate::reconcile::ResourceAction;

/// Context for executing a resource action.
pub struct ExecuteContext<'a> {
    pub client: &'a HttpClient,
    pub resource_name: &'a str,
    pub endpoint: &'a str,
    pub method: &'a str,
    pub payload: Option<&'a serde_json::Value>,
    pub auth: Option<&'a dyn AuthProvider>,
    pub logger: &'a Logger,
}

/// Result of executing an action, distinguishing success outcomes.
#[derive(Debug)]
pub enum ExecuteResult {
    /// Action performed, response body available for output extraction.
    Performed(Option<serde_json::Value>),
    /// Resource was already in desired state (skip or delete-404).
    AlreadyOk,
}

/// Execute a reconciliation action for a resource.
pub fn execute_action(
    ctx: &ExecuteContext<'_>,
    action: &ResourceAction,
) -> Result<ExecuteResult, String> {
    match action {
        ResourceAction::Skip => {
            ctx.logger.info(
                "Resource already matches desired state",
                &[("resource", ctx.resource_name), ("action", "skip")],
            );
            Ok(ExecuteResult::AlreadyOk)
        }
        ResourceAction::Create => {
            let body = ctx.payload.ok_or_else(|| {
                format!(
                    "Resource '{}' has no payload for create operation",
                    ctx.resource_name
                )
            })?;
            execute_mutation(ctx, ctx.method, body, "create")
        }
        ResourceAction::Update { .. } => {
            let body = ctx.payload.ok_or_else(|| {
                format!(
                    "Resource '{}' has no payload for update operation",
                    ctx.resource_name
                )
            })?;
            let update_method = if ctx.method.eq_ignore_ascii_case("POST") {
                "PUT"
            } else {
                ctx.method
            };
            execute_mutation(ctx, update_method, body, "update")
        }
        ResourceAction::Delete => execute_delete(ctx),
    }
}

fn execute_mutation(
    ctx: &ExecuteContext<'_>,
    method: &str,
    body: &serde_json::Value,
    action_name: &str,
) -> Result<ExecuteResult, String> {
    match ctx.client.send_json(method, ctx.endpoint, body, ctx.auth) {
        Ok(response) => {
            let status = response.status();
            let status_str = status.to_string();
            // Parse response body before logging success — a 2xx with non-JSON body
            // is treated as success with no response body available for output extraction.
            let response_body: Option<serde_json::Value> = response.into_json().ok();
            ctx.logger.info(
                &format!("Resource {action_name}d successfully"),
                &[
                    ("resource", ctx.resource_name),
                    ("action", action_name),
                    ("method", method),
                    ("endpoint", ctx.endpoint),
                    ("status", &status_str),
                ],
            );
            Ok(ExecuteResult::Performed(response_body))
        }
        Err(err) => Err(format_action_error(
            action_name,
            ctx.resource_name,
            method,
            ctx.endpoint,
            &err,
        )),
    }
}

fn execute_delete(ctx: &ExecuteContext<'_>) -> Result<ExecuteResult, String> {
    let request = ctx.client.request("DELETE", ctx.endpoint, ctx.auth)?;
    match request.call() {
        Ok(response) => {
            let status = response.status().to_string();
            ctx.logger.info(
                "Resource deleted successfully",
                &[
                    ("resource", ctx.resource_name),
                    ("action", "delete"),
                    ("method", "DELETE"),
                    ("endpoint", ctx.endpoint),
                    ("status", &status),
                ],
            );
            Ok(ExecuteResult::Performed(None))
        }
        Err(ureq::Error::Status(404, _)) => {
            ctx.logger.info(
                "Resource already absent, skipping delete",
                &[
                    ("resource", ctx.resource_name),
                    ("action", "delete"),
                    ("reason", "already absent"),
                ],
            );
            Ok(ExecuteResult::AlreadyOk)
        }
        Err(ureq::Error::Status(code, response)) => {
            let status_text = response.status_text().to_string();
            let error = format!("{code} {status_text}");
            Err(format_action_error(
                "delete",
                ctx.resource_name,
                "DELETE",
                ctx.endpoint,
                &error,
            ))
        }
        Err(e) => Err(format_action_error(
            "delete",
            ctx.resource_name,
            "DELETE",
            ctx.endpoint,
            &e.to_string(),
        )),
    }
}

/// Format an actionable error message following the architecture pattern.
///
/// Format: "Failed to {action} resource '{name}': {details} on {method} {endpoint} — {hint}"
fn format_action_error(
    action: &str,
    resource_name: &str,
    method: &str,
    endpoint: &str,
    error: &str,
) -> String {
    let hint = error_hint(error);
    format!(
        "Failed to {action} resource '{resource_name}': {error} on {method} {endpoint} — {hint}"
    )
}

/// Map common error patterns to actionable hints.
fn error_hint(error: &str) -> &'static str {
    // Check transport errors first to avoid false matches on status-code digits in URLs
    if error.contains("timeout") || error.contains("timed out") {
        "request timed out, check network connectivity"
    } else if error.contains("connection") {
        "connection failed, check network and endpoint URL"
    } else if error.contains("401") {
        "check authentication credentials"
    } else if error.contains("403") {
        "check authentication token permissions"
    } else if error.contains("404") {
        "resource or endpoint may not exist"
    } else if error.contains("409") {
        "resource may already exist or conflict with existing state"
    } else if error.contains("422") {
        "check request payload format and required fields"
    } else if error.contains("429") {
        "rate limited, try again later"
    } else if error.contains("500") || error.contains("502") || error.contains("503") {
        "server error, check API health"
    } else {
        "check API documentation and endpoint configuration"
    }
}
