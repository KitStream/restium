# Story 2.3: API Key Authentication

Status: done

## Story

As a platform engineer,
I want to configure API key authentication sent as a header or query parameter,
so that I can connect to APIs that use API key schemes.

## Acceptance Criteria

1. **Given** an auth config specifying `type: api_key` with `header_name` and `key_env`, **When** a request is made, **Then** the specified header is set with the key value from the environment variable.

2. **Given** an auth config specifying `type: api_key` with `query_param` and `key_env`, **When** a request is made, **Then** the key is appended as a query parameter.

3. **Given** an API key value, **When** it appears in any log output, **Then** it is redacted.

**Covers:** FR9, FR10

## Tasks / Subtasks

- [x] Task 1: Implement ApiKeyAuthProvider (AC: #1, #2)
  - [x] `src/auth/api_key.rs` with header mode and query param mode via `ApiKeyMode` enum
  - [x] Validates exactly one of header_name/query_param is set

- [x] Task 2: Update auth provider factory (AC: #1, #2)
  - [x] `create_auth_provider()` now handles ApiKey variant

- [x] Task 3: Write API key auth tests (AC: #1, #2, #3)
  - [x] 6 new tests: header mode, query param, missing env, neither, both, factory

- [x] Task 4: Update CHANGELOG.md
  - [x] Added API key auth entry

- [x] Task 5: Validate full pipeline
  - [x] All 95 tests pass, zero clippy warnings, release builds

## Dev Notes

### Architecture Compliance

- **Module:** `src/auth/api_key.rs` per architecture directory structure
- **Credentials from env vars only (FR10)**
- **Logger redaction:** Logger already redacts keys containing `api_key` — no extra work needed (AC #3)

### API Key Delivery Modes

Two mutually exclusive modes:
1. **Header mode:** `header_name: "X-API-Key"` — sets the named header
2. **Query param mode:** `query_param: "api_key"` — appends `?api_key=<value>` to the URL

For query param mode, `apply()` needs to modify the request URL. With ureq, we can use `request.query("param", "value")` to append query parameters.

### AuthConfig for ApiKey

Already defined in `src/config/mod.rs`:
```rust
ApiKey {
    key_env: String,
    header_name: Option<String>,
    query_param: Option<String>,
}
```

### Previous Story Intelligence

- `AuthProvider` trait: `fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String>`
- Pattern from bearer.rs: read env var in `new()`, store value, apply in `apply()`
- Factory in `src/auth/mod.rs` — just needs the ApiKey match arm updated
- Tests use unique env var names and `unsafe { std::env::set_var/remove_var }`
- `#[derive(Debug)]` needed on provider structs

### References

- [Source: _bmad-output/planning-artifacts/epics.md#Story 2.3] — Acceptance criteria
- [Source: _bmad-output/planning-artifacts/architecture.md#Authentication & Security] — AuthProvider pattern

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- `ApiKeyAuthProvider` with internal `ApiKeyMode` enum (Header/QueryParam)
- Validates mutually exclusive header_name/query_param at construction time
- Query param mode uses `request.query()` which appends to URL
- Header mode uses `request.set()` for custom header
- 6 new tests (95 total across all files)

### File List

- `src/auth/api_key.rs` (new — ApiKeyAuthProvider with header/query modes)
- `src/auth/mod.rs` (modified — added api_key module, updated factory)
- `tests/auth_test.rs` (modified — 6 new API key tests)
- `CHANGELOG.md` (modified — API key entry)
