pub mod diff;
pub mod execute;
pub mod state;

use std::collections::HashMap;

use crate::auth::{self, AuthProvider};
use crate::config::{ResourceSpec, SpecFile};
use crate::graph::DependencyGraph;
use crate::http::HttpClient;
use crate::logging::Logger;
use crate::reference::{self, OutputStore};

use execute::{ExecuteContext, ExecuteResult, execute_action};

/// The action to take for a resource during reconciliation.
#[derive(Debug, PartialEq)]
pub enum ResourceAction {
    /// Resource does not exist in the API — send a create request.
    Create,
    /// Resource exists but differs from desired state — send an update request.
    Update { actual: serde_json::Value },
    /// Resource matches desired state — no operation needed.
    Skip,
    /// Resource is marked for deletion.
    Delete,
}

/// Determine the action for a resource by comparing desired state against actual state.
///
/// - `actual` is `None` when the resource does not exist (GET returned 404).
/// - When `actual` matches `desired` (key-order-independent), the resource is skipped.
/// - When `actual` differs from `desired`, the resource needs an update.
pub fn compute_action(
    desired: &serde_json::Value,
    actual: Option<&serde_json::Value>,
) -> ResourceAction {
    match actual {
        None => ResourceAction::Create,
        Some(actual_val) => {
            if diff::json_equal(desired, actual_val) {
                ResourceAction::Skip
            } else {
                ResourceAction::Update {
                    actual: actual_val.clone(),
                }
            }
        }
    }
}

/// Reconciliation summary counters.
struct Summary {
    created: u32,
    updated: u32,
    deleted: u32,
    skipped: u32,
    failed: u32,
}

/// Orchestrate reconciliation of all resources in a spec file.
///
/// Parses the dependency graph, sorts topologically, and for each resource:
/// resolves references → discovers state → computes action → executes → extracts outputs.
///
/// Delete resources are processed in reverse topological order.
/// Returns `Ok(())` if all resources succeed, `Err` if any fail.
pub fn reconcile(
    spec: &SpecFile,
    client: &HttpClient,
    auth: Option<&dyn AuthProvider>,
    logger: &Logger,
) -> Result<(), String> {
    let graph = DependencyGraph::build(&spec.resources)?;
    let topo_order = graph.topological_sort()?;

    let resource_map: HashMap<&str, &ResourceSpec> = spec
        .resources
        .iter()
        .map(|r| (r.name.as_str(), r))
        .collect();

    let mut output_store = OutputStore::new();
    let mut summary = Summary {
        created: 0,
        updated: 0,
        deleted: 0,
        skipped: 0,
        failed: 0,
    };
    let mut errors: Vec<String> = Vec::new();

    // Separate delete and non-delete resources
    let (non_delete_order, delete_order): (Vec<&str>, Vec<&str>) =
        topo_order.iter().map(|s| s.as_str()).partition(|name| {
            resource_map.get(name).and_then(|r| r.action.as_deref()) != Some("delete")
        });

    // Process non-delete resources in topological order
    for name in &non_delete_order {
        let resource = resource_map[name];
        let resource_auth = resolve_resource_auth(resource, client, auth)?;
        let effective_auth = resource_auth.as_deref().or(auth);
        if let Err(e) = process_resource(
            resource,
            spec,
            client,
            effective_auth,
            logger,
            &mut output_store,
            &mut summary,
        ) {
            summary.failed += 1;
            logger.error(&e, &[("resource", name)]);
            errors.push(e);
        }
    }

    // Process delete resources in reverse topological order
    for name in delete_order.iter().rev() {
        let resource = resource_map[name];
        let resource_auth = resolve_resource_auth(resource, client, auth)?;
        let effective_auth = resource_auth.as_deref().or(auth);
        if let Err(e) = process_delete_resource(
            resource,
            spec,
            client,
            effective_auth,
            logger,
            &output_store,
            &mut summary,
        ) {
            summary.failed += 1;
            logger.error(&e, &[("resource", name)]);
            errors.push(e);
        }
    }

    // Log summary
    let created_s = summary.created.to_string();
    let updated_s = summary.updated.to_string();
    let deleted_s = summary.deleted.to_string();
    let skipped_s = summary.skipped.to_string();
    let failed_s = summary.failed.to_string();
    logger.info(
        "Reconciliation complete",
        &[
            ("created", &created_s),
            ("updated", &updated_s),
            ("deleted", &deleted_s),
            ("skipped", &skipped_s),
            ("failed", &failed_s),
        ],
    );

    if errors.is_empty() {
        Ok(())
    } else {
        Err(format!(
            "{} resource(s) failed during reconciliation",
            errors.len()
        ))
    }
}

/// Resolve per-resource auth override. Returns `Some(provider)` if the resource
/// has its own auth config, `None` to fall back to global auth.
fn resolve_resource_auth(
    resource: &ResourceSpec,
    client: &HttpClient,
    _global_auth: Option<&dyn AuthProvider>,
) -> Result<Option<Box<dyn AuthProvider>>, String> {
    match &resource.auth {
        Some(config) => {
            let provider =
                auth::create_auth_provider(config, Some(client.agent())).map_err(|e| {
                    format!(
                        "Resource '{}' auth configuration failed: {e}",
                        resource.name
                    )
                })?;
            Ok(Some(provider))
        }
        None => Ok(None),
    }
}

fn process_resource(
    resource: &ResourceSpec,
    spec: &SpecFile,
    client: &HttpClient,
    auth: Option<&dyn AuthProvider>,
    logger: &Logger,
    output_store: &mut OutputStore,
    summary: &mut Summary,
) -> Result<(), String> {
    let base_url = resource
        .effective_base_url(&spec.global)
        .unwrap_or_default();

    // Resolve references in endpoint
    let resolved_endpoint =
        reference::resolve_string(&format!("{base_url}{}", resource.endpoint), output_store)?;

    // Resolve references in payload
    let resolved_payload = match &resource.payload {
        Some(p) => Some(reference::resolve_references(p, output_store)?),
        None => None,
    };

    // Skip state discovery if there is no payload (nothing to compare or send)
    let actual = if resolved_payload.is_some() {
        if let Some(ref read_ep) = resource.read_endpoint {
            let resolved_read_ep =
                reference::resolve_string(&format!("{base_url}{read_ep}"), output_store)?;
            state::discover_state(client, &resolved_read_ep, auth)?
        } else {
            None
        }
    } else {
        None
    };

    // Compute action
    let action = if let Some(ref payload) = resolved_payload {
        compute_action(payload, actual.as_ref())
    } else {
        ResourceAction::Skip
    };

    // Execute action
    let ctx = ExecuteContext {
        client,
        resource_name: &resource.name,
        endpoint: &resolved_endpoint,
        method: resource.effective_method(),
        payload: resolved_payload.as_ref(),
        auth,
        logger,
    };

    let result = execute_action(&ctx, &action)?;

    // Update summary and extract response body
    let response_body = match result {
        ExecuteResult::Performed(body) => {
            match action {
                ResourceAction::Create => summary.created += 1,
                ResourceAction::Update { .. } => summary.updated += 1,
                ResourceAction::Skip => summary.skipped += 1,
                // Delete resources are handled by process_delete_resource
                ResourceAction::Delete => {
                    unreachable!("delete resources use process_delete_resource")
                }
            }
            body
        }
        ExecuteResult::AlreadyOk => {
            summary.skipped += 1;
            None
        }
    };

    // Extract outputs if configured
    if let Some(ref output_rules) = resource.outputs {
        if let Some(ref body) = response_body {
            reference::extract_outputs(output_store, &resource.name, body, output_rules)?;
        } else if let Some(ref actual_body) = actual {
            // For skipped resources, extract from the actual state
            reference::extract_outputs(output_store, &resource.name, actual_body, output_rules)?;
        }
    }

    Ok(())
}

fn process_delete_resource(
    resource: &ResourceSpec,
    spec: &SpecFile,
    client: &HttpClient,
    auth: Option<&dyn AuthProvider>,
    logger: &Logger,
    output_store: &OutputStore,
    summary: &mut Summary,
) -> Result<(), String> {
    let base_url = resource
        .effective_base_url(&spec.global)
        .unwrap_or_default();
    let endpoint =
        reference::resolve_string(&format!("{base_url}{}", resource.endpoint), output_store)?;

    let ctx = ExecuteContext {
        client,
        resource_name: &resource.name,
        endpoint: &endpoint,
        method: "DELETE",
        payload: None,
        auth,
        logger,
    };

    match execute_action(&ctx, &ResourceAction::Delete)? {
        ExecuteResult::Performed(_) => summary.deleted += 1,
        ExecuteResult::AlreadyOk => summary.skipped += 1,
    }

    Ok(())
}
