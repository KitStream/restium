# Story 3.1: Dependency Graph & Topological Sort

Status: done

## Story

As a platform engineer,
I want resources to be processed in dependency order with cycle detection,
so that dependent resources always have their prerequisites satisfied before execution.

## Acceptance Criteria

1. **Given** a spec with resources A, B, C where B `depends_on: [A]` and C `depends_on: [B]`, **When** the dependency graph is built and sorted, **Then** the execution order is A -> B -> C.

2. **Given** a spec with implicit dependencies via references (e.g., resource A's payload contains `${resource_b.output.id}`), **When** the dependency graph is built, **Then** A depends on B and B is processed before A.

3. **Given** a spec where resources form a cycle (A -> B -> C -> A), **When** the graph is sorted, **Then** an error message lists the cycle path and the process exits with code 2.

4. **Given** a spec with both explicit `depends_on` and implicit reference dependencies, **When** the graph is built, **Then** both dependency types are merged into a single DAG.

5. **Given** a spec with independent resources (no dependencies between them), **When** the graph is sorted, **Then** a valid topological order is produced (any order is acceptable).

**Covers:** FR5, FR20, FR22

## Tasks / Subtasks

- [x] Task 1: Create `src/graph/mod.rs` module with petgraph-based dependency graph (AC: #1, #2, #4, #5)
  - [x] Add `petgraph` dependency to Cargo.toml
  - [x] Define `DependencyGraph` struct wrapping `petgraph::graph::DiGraph`
  - [x] Implement `build(resources: &[ResourceSpec]) -> Result<DependencyGraph, String>` that:
    - Adds each resource as a node (keyed by name)
    - Adds edges for explicit `depends_on` entries
    - Extracts implicit dependencies from `${resource.output.field}` refs in endpoint, payload, and read_endpoint
    - Validates that all dependency targets exist
  - [x] Implement `topological_sort(&self) -> Result<Vec<String>, String>` returning resource names in execution order

- [x] Task 2: Implement cycle detection with path reporting (AC: #3)
  - [x] Use `petgraph::algo::toposort()` which returns cycle error
  - [x] On cycle, use DFS to extract the full cycle path
  - [x] Format cycle error as: `"Circular dependency detected: a -> b -> c -> a"`

- [x] Task 3: Refactor validation.rs to use the new graph module (AC: #1-#5)
  - [x] Replace the existing DFS-based cycle detection in `validation.rs` with `DependencyGraph`
  - [x] Keep reference validation (broken refs) in validation.rs
  - [x] `validate_spec()` should call `DependencyGraph::build()` and report cycle errors

- [x] Task 4: Register graph module in `src/lib.rs` (AC: all)
  - [x] Add `pub mod graph;` to lib.rs

- [x] Task 5: Write tests in `tests/graph_test.rs` (AC: #1-#5)
  - [x] Test linear chain: A -> B -> C produces correct order
  - [x] Test implicit deps from payload references
  - [x] Test implicit deps from endpoint references
  - [x] Test mixed explicit + implicit dependencies
  - [x] Test cycle detection with path reporting
  - [x] Test independent resources (no deps)
  - [x] Test single resource (trivial case)
  - [x] Test depends_on referencing non-existent resource (error)
  - [x] Test complex diamond dependencies (A -> B, A -> C, B -> D, C -> D)

- [x] Task 6: Update CHANGELOG.md
  - [x] Added: Dependency graph module with petgraph-based topological sort and cycle detection

## Dev Notes

### Architecture Compliance

- **Module location:** `src/graph/mod.rs` per architecture doc directory-style modules
- **Crate:** `petgraph` — specified in architecture as the graph library
- **Error handling:** `Result<T, String>` with `.map_err()` context — no `unwrap()` in non-test code
- **Tests:** All in `tests/graph_test.rs` — no inline `#[cfg(test)]`

### Existing Reference Extraction

`src/config/validation.rs` already has reference extraction functions that MUST be reused:
- `extract_refs_from_string(s: &str) -> Vec<(String, String)>` — parses `${name.output.field}` patterns
- `extract_references_from_value(value: &serde_json::Value) -> Vec<(String, String)>` — recursively scans JSON

These functions are currently private to validation.rs. Options:
1. **Preferred:** Make them `pub` and call from graph module via `crate::config::validation::`
2. Alternative: Move shared extraction logic to config/mod.rs

### Existing Cycle Detection

`validation.rs` (lines ~130-203) has a DFS-based cycle detection. This MUST be replaced by the petgraph-based implementation to avoid duplication. After refactoring:
- `validate_spec()` should delegate cycle detection to `DependencyGraph::build()` + `topological_sort()`
- Keep the reference existence checks (broken refs pointing to non-existent resources) in validation.rs

### petgraph Usage Pattern

```rust
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::algo::toposort;
use std::collections::HashMap;

pub struct DependencyGraph {
    graph: DiGraph<String, ()>,
    node_indices: HashMap<String, NodeIndex>,
}

impl DependencyGraph {
    pub fn build(resources: &[ResourceSpec]) -> Result<Self, String> {
        let mut graph = DiGraph::new();
        let mut node_indices = HashMap::new();

        // Add nodes
        for r in resources {
            let idx = graph.add_node(r.name.clone());
            node_indices.insert(r.name.clone(), idx);
        }

        // Add edges (depends_on + implicit refs)
        // ...

        Ok(Self { graph, node_indices })
    }

    pub fn topological_sort(&self) -> Result<Vec<String>, String> {
        match toposort(&self.graph, None) {
            Ok(indices) => Ok(indices.iter().map(|i| self.graph[*i].clone()).collect()),
            Err(cycle) => {
                // Extract cycle path for error message
                Err(format!("Circular dependency detected: ..."))
            }
        }
    }
}
```

### Cycle Path Reporting

`petgraph::algo::toposort` returns `Err(Cycle(NodeIndex))` with the node involved in a cycle, but does NOT give the full cycle path. To report the path (e.g., "a -> b -> c -> a"), you need additional DFS after detecting the cycle. Use the existing DFS logic pattern from validation.rs as a reference for path extraction.

### Key Types from Config

```rust
// From src/config/mod.rs
pub struct ResourceSpec {
    pub name: String,
    pub endpoint: String,
    pub depends_on: Option<Vec<String>>,
    pub payload: Option<serde_json::Value>,
    pub read_endpoint: Option<String>,
    pub outputs: Option<HashMap<String, String>>,
    // ...
}
```

### HttpClient Signature (Current)

`HttpClient::new(insecure_tls: bool, ca_bundle: Option<&str>, client_cert: Option<&str>, client_key: Option<&str>) -> Result<Self, String>`

This is NOT relevant to this story — graph module has no HTTP concerns.

### Project Structure Notes

- `src/lib.rs` currently exports: `pub mod config; pub mod logging; pub mod auth; pub mod http;`
- Add `pub mod graph;` to lib.rs
- Test file: `tests/graph_test.rs` (follows pattern of existing test files)

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Dependency Graph] — petgraph for DAG and topological sort
- [Source: _bmad-output/planning-artifacts/architecture.md#Structure Patterns] — `src/graph/mod.rs`
- [Source: _bmad-output/planning-artifacts/epics.md#Story 3.1] — Acceptance criteria
- [Source: src/config/validation.rs] — Existing reference extraction and cycle detection to refactor

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Created `src/graph/mod.rs` with `DependencyGraph` struct wrapping `petgraph::DiGraph`
- `build()` merges explicit `depends_on` + implicit `${resource.output.field}` refs into edges
- `topological_sort()` uses `petgraph::algo::toposort()` with custom DFS cycle path extraction
- Made `extract_refs_from_string` and `extract_references_from_value` public in validation.rs for reuse
- Made `config::validation` module public so graph module can import reference extraction functions
- Replaced 70-line manual DFS cycle detection in validation.rs with 5-line `check_cycles_via_graph()` delegation
- 12 new graph tests covering: linear chains, implicit refs (payload, endpoint, read_endpoint), mixed deps, cycles, self-cycles, diamonds, nested payloads, independent and single resources, unknown deps
- All 119 tests pass (107 existing + 12 new), zero clippy warnings, fmt clean

### File List

- `src/graph/mod.rs` (new — DependencyGraph with petgraph topological sort and cycle detection)
- `src/lib.rs` (modified — added `pub mod graph`)
- `src/config/mod.rs` (modified — changed `mod validation` to `pub mod validation`)
- `src/config/validation.rs` (modified — made ref extraction functions pub, replaced DFS cycle detection with DependencyGraph delegation)
- `Cargo.toml` (modified — added `petgraph = "0.7"`)
- `tests/graph_test.rs` (new — 12 tests for dependency graph)
- `CHANGELOG.md` (modified — added graph module entries)
