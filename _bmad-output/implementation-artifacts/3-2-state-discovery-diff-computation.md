# Story 3.2: State Discovery & Diff Computation

Status: done

## Story

As a platform engineer,
I want Restium to discover the current API state and compute what needs to change,
so that only necessary operations are performed.

## Acceptance Criteria

1. **Given** a resource with a configured read endpoint (GET URL), **When** reconciliation starts for that resource, **Then** the current state is fetched via GET and stored for comparison.

2. **Given** a resource where the GET returns 404, **When** the state is discovered, **Then** the resource is marked as not existing (needs creation).

3. **Given** a desired state that matches the actual state (key-order-independent JSON comparison), **When** the diff is computed, **Then** the resource is marked as "skip" and no mutation is performed.

4. **Given** a desired state that differs from the actual state, **When** the diff is computed, **Then** the resource is marked as "update".

5. **Given** JSON objects with keys in different order but same values, **When** compared, **Then** they are considered equal.

6. **Given** JSON arrays with the same elements in different order, **When** compared, **Then** they are considered different (array order is significant).

**Covers:** FR15, FR16, FR21, NFR12, NFR13

## Tasks / Subtasks

- [x] Task 1: Create `src/reconcile/` module structure (AC: all)
  - [x] Create `src/reconcile/mod.rs` — module root with `ResourceAction` enum
  - [x] Create `src/reconcile/state.rs` — state discovery via GET
  - [x] Create `src/reconcile/diff.rs` — JSON comparison logic
  - [x] Register `pub mod reconcile;` in `src/lib.rs`

- [x] Task 2: Implement `ResourceAction` enum (AC: #2, #3, #4)
  - [x] Define enum: `Create`, `Update { actual: Value }`, `Skip`, `Delete`
  - [x] Derive Debug for test assertions

- [x] Task 3: Implement state discovery in `state.rs` (AC: #1, #2)
  - [x] `discover_state(client: &HttpClient, url: &str, auth: Option<&dyn AuthProvider>) -> Result<Option<serde_json::Value>, String>`
  - [x] GET the read endpoint URL
  - [x] On 200: parse JSON body, return `Some(value)`
  - [x] On 404: return `None` (resource does not exist)
  - [x] On other status codes: return error with resource context

- [x] Task 4: Implement key-order-independent JSON comparison in `diff.rs` (AC: #3, #4, #5, #6)
  - [x] `json_equal(a: &Value, b: &Value) -> bool`
  - [x] Objects: compare as sorted key-value pairs (key-order-independent)
  - [x] Arrays: compare element-by-element in order (order IS significant)
  - [x] Primitives: standard equality
  - [x] Nested structures: recursive comparison

- [x] Task 5: Implement `compute_action()` function (AC: #2, #3, #4)
  - [x] `compute_action(desired: &Value, actual: Option<&Value>) -> ResourceAction`
  - [x] If actual is None → Create
  - [x] If actual matches desired (via `json_equal`) → Skip
  - [x] If actual differs from desired → Update

- [x] Task 6: Write tests in `tests/diff_test.rs` (AC: #3-#6)
  - [x] Equal objects with same key order
  - [x] Equal objects with different key order
  - [x] Different objects (value changed)
  - [x] Different objects (key missing)
  - [x] Equal arrays (same order)
  - [x] Different arrays (different order)
  - [x] Nested objects with different key order
  - [x] Mixed types: object vs array
  - [x] Null, bool, number equality
  - [x] compute_action returns Create when actual is None
  - [x] compute_action returns Skip when equal
  - [x] compute_action returns Update when different

- [x] Task 7: Update CHANGELOG.md
  - [x] Added: State discovery, JSON diff computation, ResourceAction enum

## Dev Notes

### Architecture Compliance

- **Module location:** `src/reconcile/mod.rs`, `src/reconcile/state.rs`, `src/reconcile/diff.rs` per architecture
- **Error handling:** `Result<T, String>` with context
- **Tests:** `tests/diff_test.rs` — no inline `#[cfg(test)]`
- **Anti-patterns:** No `unwrap()` in non-test code, no `println!()`

### HttpClient API (from Story 2.1)

```rust
impl HttpClient {
    pub fn get(&self, url: &str) -> Result<ureq::Response, String>;
    pub fn send_json(&self, method: &str, url: &str, body: &serde_json::Value, auth: Option<&dyn AuthProvider>) -> Result<ureq::Response, String>;
}
```

For state discovery, use `client.get(url)` and check response status. The HttpClient currently does NOT support auth on GET — may need to extend or use `request()` + auth.apply().

### JSON Comparison Strategy

Per architecture doc: "Custom unordered JSON value comparison — object-key-order-independent comparison while preserving array order sensitivity."

```rust
pub fn json_equal(a: &serde_json::Value, b: &serde_json::Value) -> bool {
    match (a, b) {
        (Value::Object(a_map), Value::Object(b_map)) => {
            if a_map.len() != b_map.len() { return false; }
            a_map.iter().all(|(k, v)| b_map.get(k).map_or(false, |bv| json_equal(v, bv)))
        }
        (Value::Array(a_arr), Value::Array(b_arr)) => {
            a_arr.len() == b_arr.len() && a_arr.iter().zip(b_arr).all(|(a, b)| json_equal(a, b))
        }
        _ => a == b,
    }
}
```

### Previous Story Intelligence (3.1)

- `DependencyGraph` provides topological ordering — reconcile module will consume this
- `HttpClient` is in `src/http/mod.rs` with `get()` and `send_json()` methods
- `AuthProvider` trait in `src/auth/mod.rs` with `apply()` method

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#State Comparison] — custom unordered JSON comparison
- [Source: _bmad-output/planning-artifacts/architecture.md#Structure Patterns] — reconcile/ module layout
- [Source: _bmad-output/planning-artifacts/epics.md#Story 3.2] — Acceptance criteria

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Created reconcile module with mod.rs, state.rs, and diff.rs
- ResourceAction enum: Create, Update { actual }, Skip, Delete
- json_equal() provides key-order-independent object comparison with order-sensitive arrays
- discover_state() uses HttpClient.request() + auth for authenticated GET with 404 → None
- compute_action() maps (desired, actual) → ResourceAction
- 20 new diff/action tests, all 139 total tests pass
- Zero clippy warnings, fmt clean

### File List

- `src/reconcile/mod.rs` (new — ResourceAction enum, compute_action function)
- `src/reconcile/diff.rs` (new — json_equal key-order-independent comparison)
- `src/reconcile/state.rs` (new — discover_state via authenticated GET)
- `src/lib.rs` (modified — added `pub mod reconcile`)
- `tests/diff_test.rs` (new — 20 tests for JSON comparison and action computation)
- `CHANGELOG.md` (modified — added reconcile module entries)
