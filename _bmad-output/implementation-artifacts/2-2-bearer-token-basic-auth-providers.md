# Story 2.2: Bearer Token & Basic Auth Providers

Status: done

## Story

As a platform engineer,
I want to configure bearer token or basic auth for API endpoints via environment variables,
so that I can authenticate against protected APIs without putting credentials in spec files.

## Acceptance Criteria

1. **Given** a resource or global auth config specifying `type: bearer` with `token_env: NETBIRD_TOKEN`, **When** a request is made, **Then** the `Authorization: Bearer <value>` header is set using the value from the `NETBIRD_TOKEN` environment variable.

2. **Given** a resource or global auth config specifying `type: basic` with `username_env` and `password_env`, **When** a request is made, **Then** the `Authorization: Basic <base64>` header is set using credentials from the specified environment variables.

3. **Given** an auth config referencing an environment variable that is not set, **When** the auth provider is initialized, **Then** an actionable error message identifies the missing variable and the process exits with code 2.

4. **Given** any auth credential value, **When** logged (via error messages or debug output), **Then** the value is redacted by the Logger.

**Covers:** FR7, FR8, FR10

## Tasks / Subtasks

- [x] Task 1: Implement BearerAuthProvider (AC: #1, #3)
  - [x] `src/auth/bearer.rs` with `BearerAuthProvider` — reads env var, sets `Authorization: Bearer` header

- [x] Task 2: Implement BasicAuthProvider (AC: #2, #3)
  - [x] `src/auth/basic.rs` with `BasicAuthProvider` — reads env vars, base64 encodes, sets `Authorization: Basic` header
  - [x] Added `base64 = "0.22"` as direct dependency

- [x] Task 3: Create auth provider factory (AC: #1, #2, #3)
  - [x] `create_auth_provider()` matches AuthConfig variants, returns `Box<dyn AuthProvider>`
  - [x] ApiKey/Oidc/Mtls return "not yet implemented" errors

- [x] Task 4: Write auth provider unit tests (AC: #1, #2, #3)
  - [x] 9 tests in `tests/auth_test.rs` covering both providers and factory

- [x] Task 5: Update CHANGELOG.md
  - [x] Added bearer/basic auth entries

- [x] Task 6: Validate full pipeline
  - [x] All 90 tests pass, zero clippy warnings, release builds

## Dev Notes

### Architecture Compliance

- **Module:** `src/auth/bearer.rs` and `src/auth/basic.rs` per architecture directory structure
- **AuthProvider trait:** Already defined in `src/auth/mod.rs` from Story 2.1
- **Credentials from env vars only (FR10):** Never store actual credentials in structs — read at construction time and store the value, not the env var name
- **Error handling:** `Result<T, String>` with actionable messages including env var name
- **Secret redaction:** Logger already redacts `authorization`, `token`, `password` keys — no extra work needed (AC #4)
- **base64:** The `base64` crate is already a transitive dependency of `ureq`/`rustls`. Add as direct dependency for explicit use.

### Bearer Auth Design

```rust
pub struct BearerAuthProvider {
    token: String,
}

impl BearerAuthProvider {
    pub fn new(token_env: &str) -> Result<Self, String> {
        let token = std::env::var(token_env)
            .map_err(|_| format!("Environment variable '{token_env}' is not set — required for bearer token authentication"))?;
        Ok(Self { token })
    }
}

impl AuthProvider for BearerAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        Ok(request.set("Authorization", &format!("Bearer {}", self.token)))
    }
}
```

### Basic Auth Design

```rust
pub struct BasicAuthProvider {
    encoded: String,  // base64(username:password)
}

impl BasicAuthProvider {
    pub fn new(username_env: &str, password_env: &str) -> Result<Self, String> {
        let username = std::env::var(username_env)
            .map_err(|_| format!("Environment variable '{username_env}' is not set — required for basic authentication"))?;
        let password = std::env::var(password_env)
            .map_err(|_| format!("Environment variable '{password_env}' is not set — required for basic authentication"))?;
        let encoded = base64::encode(format!("{username}:{password}"));
        Ok(Self { encoded })
    }
}
```

### Testing with Environment Variables

Tests that set env vars must be careful about test parallelism. Options:
- Use unique env var names per test to avoid conflicts
- Tests that read env vars should use `std::env::set_var` with unique names

```rust
// Use unique env var names per test
std::env::set_var("TEST_BEARER_TOKEN_1", "my-secret-token");
let provider = BearerAuthProvider::new("TEST_BEARER_TOKEN_1")?;
```

### base64 Dependency

`base64` v0.22 is already a transitive dep (from rustls). Add it as direct:
```toml
base64 = "0.22"
```

### Previous Story Intelligence

- `AuthProvider` trait in `src/auth/mod.rs`: `fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String>`
- `AuthConfig` enum in `src/config/mod.rs` already has `Bearer { token_env }` and `Basic { username_env, password_env }` variants
- `HttpClient::send_json()` and `request()` accept `Option<&dyn AuthProvider>`
- Logger already redacts keys containing `authorization`, `token`, `password` etc.

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Authentication & Security] — AuthProvider trait, apply pattern
- [Source: _bmad-output/planning-artifacts/epics.md#Story 2.2] — Acceptance criteria, FR coverage

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- BearerAuthProvider reads token from env var at construction, stores value (not env var name)
- BasicAuthProvider reads username+password from env vars, base64 encodes `user:pass` at construction
- Both providers use `#[derive(Debug)]` for test ergonomics
- Added `base64 = "0.22"` as direct dependency (was transitive via rustls)
- Factory function handles all 5 AuthConfig variants, returns "not yet implemented" for 3
- Tests use `unsafe { std::env::set_var/remove_var }` with unique env var names per test
- Verified header values via `request.header("Authorization")`
- 9 new tests (90 total)

### File List

- `src/auth/bearer.rs` (new — BearerAuthProvider)
- `src/auth/basic.rs` (new — BasicAuthProvider)
- `src/auth/mod.rs` (modified — added mod declarations, factory function, re-exports)
- `Cargo.toml` (modified — added base64 dependency)
- `tests/auth_test.rs` (new — 9 auth provider tests)
- `CHANGELOG.md` (modified — added auth entries)
