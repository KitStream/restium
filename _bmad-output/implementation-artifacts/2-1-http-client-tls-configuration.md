# Story 2.1: HTTP Client & TLS Configuration

Status: done

## Story

As a platform engineer,
I want Restium to make HTTPS requests with TLS verification by default and support custom CA bundles,
so that I can connect securely to APIs with internal or self-signed certificates.

## Acceptance Criteria

1. **Given** no TLS flags are set, **When** Restium makes an HTTPS request, **Then** TLS certificates are verified against the system CA bundle.

2. **Given** the `--insecure-tls` flag is set, **When** Restium makes an HTTPS request, **Then** TLS certificate verification is skipped.

3. **Given** a custom CA bundle path is configured in the spec file, **When** Restium makes an HTTPS request, **Then** the custom CA bundle is used for certificate verification.

4. **Given** a custom CA bundle path that does not exist, **When** Restium attempts to load it, **Then** an actionable error message is returned and the process exits with code 2.

5. **Given** the HTTP client wrapper, **When** an `AuthProvider` is configured for the request, **Then** the provider's `apply()` method is called to attach credentials before sending.

**Covers:** FR13, FR14, NFR3

## Tasks / Subtasks

- [x] Task 1: Add `ca_bundle` field to GlobalConfig (AC: #3, #4)
  - [x] Added `ca_bundle: Option<String>` to GlobalConfig

- [x] Task 2: Create `src/auth/mod.rs` with AuthProvider trait (AC: #5)
  - [x] `AuthProvider` trait with `apply(&self, request: ureq::Request) -> Result<ureq::Request, String>`

- [x] Task 3: Create `src/http/mod.rs` with HttpClient (AC: #1, #2, #3, #4, #5)
  - [x] `HttpClient` wrapping `ureq::Agent` with configurable TLS
  - [x] Default: webpki roots TLS verification
  - [x] Insecure: custom `NoVerifier` implementing `ServerCertVerifier`
  - [x] Custom CA: loads PEM via `rustls-pemfile`, builds `RootCertStore`
  - [x] Added `rustls` and `rustls-pemfile` as direct dependencies
  - [x] Added `json` feature to ureq for `send_json` support

- [x] Task 4: Implement request methods on HttpClient (AC: #5)
  - [x] `get()`, `send_json()`, `request()` with optional `&dyn AuthProvider`

- [x] Task 5: Integrate HttpClient creation into main.rs (AC: #1, #2)
  - [x] Refactored: extracted `load_and_validate()` helper
  - [x] Both commands create HttpClient after validation (validates CA bundle)
  - [x] `insecure_tls` passed from CLI to `execute()`

- [x] Task 6: Write HttpClient unit tests (AC: #1, #2, #3, #4)
  - [x] 6 tests in `tests/http_test.rs` with test CA certificate fixture

- [x] Task 7: Write e2e CLI tests (AC: #2, #4)
  - [x] 2 new e2e tests: bad CA bundle exits 2, --insecure-tls accepted

- [x] Task 8: Update CHANGELOG.md
  - [x] Added HTTP client, TLS, CA bundle entries

- [x] Task 9: Validate full pipeline
  - [x] All 81 tests pass, zero clippy warnings, release builds

## Dev Notes

### Architecture Compliance

- **Modules:** `src/http/mod.rs` and `src/auth/mod.rs` — directory-style modules per architecture
- **HTTP client:** `ureq` v2 synchronous, `rustls` for TLS — already in Cargo.toml
- **AuthProvider trait:** Defined in `src/auth/mod.rs`, implementations in separate files (Stories 2.2-2.5)
- **Logger:** Not directly used by HttpClient — errors propagated as `Result<_, String>` to callers who log
- **No new dependencies:** `ureq` with `tls` feature already includes `rustls`. May need `rustls` directly for custom TLS config
- **Anti-patterns:** No `unwrap()` in non-test code. No `println!()`.

### ureq v2 TLS Configuration

`ureq` v2 uses `rustls` under the hood. To configure TLS:

```rust
use ureq::AgentBuilder;

// Default (system CA roots via webpki-roots):
let agent = AgentBuilder::new().build();

// Insecure (skip verification):
// ureq v2 doesn't have a direct "insecure" flag.
// Need to create a custom rustls ClientConfig with a danger verifier.

// Custom CA bundle:
// Load PEM certificates, add to rustls RootCertStore, create ClientConfig, pass to ureq.
```

For insecure TLS and custom CA, we need to access `rustls` directly. Check if `rustls` needs to be added as a direct dependency or if it's accessible via ureq's re-exports.

**Key consideration:** `ureq` v2 with `tls` feature uses `rustls` v0.23. The `ureq::AgentBuilder` has `.tls_config(Arc<rustls::ClientConfig>)` method for custom TLS configuration. We may need to add `rustls` as a direct dependency for:
- `rustls::ClientConfig`
- `rustls::RootCertStore`
- `rustls::crypto::ring::default_provider()`
- Custom `ServerCertVerifier` for insecure mode

Add to Cargo.toml if needed:
```toml
rustls = { version = "0.23", default-features = false, features = ["ring"] }
rustls-pemfile = "2"
```

### AuthProvider Trait Design

```rust
pub trait AuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String>;
}
```

Story 2.1 defines the trait only. No implementations yet. HttpClient methods accept `Option<&dyn AuthProvider>`.

### HttpClient API Design

```rust
pub struct HttpClient {
    agent: ureq::Agent,
}

impl HttpClient {
    pub fn new(insecure_tls: bool, ca_bundle: Option<&str>) -> Result<Self, String> { ... }
    pub fn get(&self, url: &str) -> Result<ureq::Response, String> { ... }
    pub fn send_json(&self, method: &str, url: &str, body: &serde_json::Value, auth: Option<&dyn AuthProvider>) -> Result<ureq::Response, String> { ... }
}
```

### Error Format for HTTP

Per architecture error message pattern:
- `"Failed to {action}: {status_code} {status_text} on {method} {endpoint} — {hint}"`
- Never include raw response bodies (may contain secrets)

### GlobalConfig Extension

Add `ca_bundle` field to `GlobalConfig`:
```rust
pub struct GlobalConfig {
    pub base_url: Option<String>,
    pub default_headers: Option<HashMap<String, String>>,
    pub auth: Option<AuthConfig>,
    pub ca_bundle: Option<String>,  // NEW
}
```

### Previous Story Intelligence

- `ureq = { version = "2", features = ["tls"], default-features = false }` already in Cargo.toml
- `--insecure-tls` flag already parsed in CLI (from Story 1.1), available as `cli.insecure_tls`
- main.rs `execute()` takes `Commands` and `&Logger`, returns `Result<(), (u8, String)>`
- Config types in `src/config/mod.rs`, lib exports via `src/lib.rs`
- 72 tests currently passing

### Testing Considerations

- Can't easily test actual HTTPS connections in unit tests without a mock server
- Focus unit tests on: client construction, CA bundle loading, error handling
- e2e tests: verify CLI accepts the flags and handles bad CA bundle paths
- Actual HTTP request testing comes in Story 3.2+ with mock servers

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#HTTP Client] — ureq v2, rustls, no default features
- [Source: _bmad-output/planning-artifacts/architecture.md#Authentication & Security] — AuthProvider trait pattern
- [Source: _bmad-output/planning-artifacts/architecture.md#Architectural Boundaries] — http depends on logging, auth
- [Source: _bmad-output/planning-artifacts/epics.md#Story 2.1] — Acceptance criteria, FR coverage

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Added `rustls = "0.23"` and `rustls-pemfile = "2"` as direct dependencies for custom TLS config
- Added `json` feature to `ureq` for `send_json()` method
- `NoVerifier` implements `rustls::client::danger::ServerCertVerifier` for insecure mode
- CA bundle loading: reads PEM, parses certs via `rustls_pemfile::certs()`, builds `RootCertStore`
- Empty CA bundles (no valid certs) produce actionable error
- Refactored main.rs: extracted `load_and_validate()` to eliminate code duplication
- `execute()` now takes `insecure_tls: bool` parameter
- Test CA certificate fixture generated via openssl in `tests/fixtures/test-ca.pem`
- 9 new tests (6 http + 2 e2e + 1 config), 81 total

### File List

- `src/auth/mod.rs` (new — AuthProvider trait)
- `src/http/mod.rs` (new — HttpClient with TLS, CA bundle, insecure mode)
- `src/config/mod.rs` (modified — added ca_bundle to GlobalConfig)
- `src/lib.rs` (modified — added pub mod auth, http)
- `src/main.rs` (modified — HttpClient integration, load_and_validate refactor)
- `Cargo.toml` (modified — added rustls, rustls-pemfile, ureq json feature)
- `tests/http_test.rs` (new — 6 HttpClient tests)
- `tests/fixtures/test-ca.pem` (new — test CA certificate)
- `tests/e2e/cli_test.rs` (modified — 2 new TLS-related e2e tests)
- `CHANGELOG.md` (modified — HTTP client entries)
