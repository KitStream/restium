# Story 3.3: Resource Create & Update Operations

Status: done

## Story

As a platform engineer,
I want Restium to create missing resources and update changed ones,
so that the API state converges to my declared spec.

## Acceptance Criteria

1. **Given** a resource marked as "create" (does not exist in API), **When** the operation is executed, **Then** a POST (or configured method) is sent with the resource payload as JSON and the response is logged with resource name, method, endpoint, and status code.

2. **Given** a resource marked as "update" (exists but differs), **When** the operation is executed, **Then** a PUT (or configured method) is sent with the updated payload.

3. **Given** a resource marked as "skip" (already matches), **When** the operation is executed, **Then** no HTTP request is made and the skip is logged.

4. **Given** a create or update operation that returns an error (e.g., 403, 500), **When** the error occurs, **Then** the error message includes: resource name, HTTP method, endpoint, status code, and an actionable hint.

5. **Given** an error response body that may contain secrets, **When** the error is logged, **Then** raw response bodies are not included in the error message.

**Covers:** FR17, FR18, FR21, FR31, FR32

## Tasks / Subtasks

- [x] Task 1: Create `src/reconcile/execute.rs` (AC: #1, #2, #3)
  - [ ] `execute_action(client, resource, action, auth, logger) -> Result<Option<Value>, String>`
  - [ ] Create: send POST (or resource method) with payload, log success
  - [ ] Update: send PUT (or resource method) with payload, log success
  - [ ] Skip: log skip, return Ok(None)
  - [ ] Return response body as Option<Value> for output extraction

- [x] Task 2: Implement actionable error messages (AC: #4, #5)
  - [ ] Error format: "Failed to {action} resource '{name}': {status} {text} on {method} {endpoint} — {hint}"
  - [ ] Never include raw response bodies in errors
  - [ ] Map common status codes to hints (401→auth, 403→permissions, 404→not found, 409→conflict, 5xx→server)

- [x] Task 3: Implement structured logging for operations (AC: #1, #2, #3)
  - [ ] Log create/update/skip/delete with consistent key-value pairs
  - [ ] Keys: resource, action, method, endpoint, status (per architecture)

- [x] Task 4: Write tests for execute module
  - [ ] Test skip action logs and returns None
  - [ ] Test error message format includes all required fields
  - [ ] Test error hints for common status codes

- [x] Task 5: Update CHANGELOG.md

## Dev Notes

### Architecture Compliance

- **Module:** `src/reconcile/execute.rs` per architecture
- **Error format:** "Failed to {action} resource '{resource}': {status_code} {status_text} on {method} {endpoint} — {hint}"
- **Log keys:** resource, action, method, endpoint, status (per architecture log conventions)
- **Security:** Never include raw response bodies in error messages

### HttpClient API

```rust
pub fn send_json(&self, method: &str, url: &str, body: &Value, auth: Option<&dyn AuthProvider>) -> Result<Response, String>;
```

### Logger API

```rust
impl Logger {
    pub fn info(&self, message: &str, kvs: &[(&str, &str)]);
    pub fn warn(&self, message: &str, kvs: &[(&str, &str)]);
    pub fn error(&self, message: &str, kvs: &[(&str, &str)]);
}
```

### ResourceSpec relevant fields

- `name` — resource identifier for logging
- `endpoint` — API endpoint
- `method` — HTTP method (defaults to POST via `effective_method()`)
- `payload` — JSON body
- `base_url` — combined with endpoint for full URL

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Error Message Patterns]
- [Source: _bmad-output/planning-artifacts/architecture.md#Log Key-Value Conventions]
- [Source: _bmad-output/planning-artifacts/epics.md#Story 3.3]

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Created execute.rs with ExecuteContext struct and execute_action function
- Create sends POST (or configured method), Update auto-switches POST→PUT
- Skip logs and returns None, Delete deferred to Story 3.5
- Actionable error format: "Failed to {action} resource '{name}': {error} on {method} {endpoint} — {hint}"
- Error hints for 401, 403, 404, 409, 422, 429, 5xx, timeout, connection errors
- 8 new execute tests, all 147 total tests pass, clippy clean

### File List

- `src/reconcile/execute.rs` (new — ExecuteContext, execute_action, error formatting)
- `src/reconcile/mod.rs` (modified — added `pub mod execute`)
- `tests/execute_test.rs` (new — 8 tests for execute actions and error messages)
- `CHANGELOG.md` (modified — added execute module entries)
