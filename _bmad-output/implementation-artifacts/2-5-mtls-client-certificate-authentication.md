# Story 2.5: mTLS Client Certificate Authentication

Status: done

## Story

As a platform engineer,
I want to configure mutual TLS with client certificates,
so that I can connect to APIs that require certificate-based authentication.

## Acceptance Criteria

1. **Given** an auth config specifying `type: mtls` with `client_cert_path` and `client_key_path`, **When** a TLS connection is established, **Then** the client certificate and key are presented to the server during the TLS handshake.

2. **Given** a client certificate or key file that does not exist or is malformed, **When** Restium attempts to load it, **Then** an actionable error message identifies the problematic file and the process exits with code 2.

3. **Given** mTLS combined with a custom CA bundle, **When** a connection is established, **Then** both the client certificate and the custom CA are used.

**Covers:** FR12

## Tasks / Subtasks

- [x] Task 1: Implement mTLS support in HttpClient (AC: #1, #2, #3)
  - [x] Extended `HttpClient::new()` with `client_cert` and `client_key` optional params
  - [x] Refactored TLS config into `build_root_store()` and `load_client_identity()` helpers
  - [x] Uses `.with_client_auth_cert()` when mTLS paths are provided
  - [x] CA bundle + mTLS combination works via shared root store
  - [x] Added `webpki-roots = "0.26"` as direct dependency for explicit default root store

- [x] Task 2: Implement MtlsAuthProvider (AC: #1)
  - [x] `src/auth/mtls.rs` — validates file existence at construction, no-op `apply()`

- [x] Task 3: Update auth factory and HttpClient creation flow (AC: #1, #3)
  - [x] Factory now handles all 5 AuthConfig variants (no "not yet implemented" remaining)
  - [x] main.rs: `extract_mtls_paths()` + `create_http_client()` helpers

- [x] Task 4: Write mTLS tests (AC: #1, #2, #3)
  - [x] 6 new http tests + 2 auth tests = 8 new tests (12 http total)

- [x] Task 5: Update CHANGELOG.md
  - [x] Added mTLS entries

- [x] Task 6: Validate full pipeline
  - [x] All 104 tests pass, zero clippy warnings, release builds

## Dev Notes

### Architecture Compliance

- **mTLS is a TLS-layer concern, not a per-request header** — unlike Bearer/Basic/ApiKey, mTLS configures the TLS handshake itself
- **MtlsAuthProvider::apply() is a no-op** — the client cert is configured on the ureq Agent, not on individual requests
- **Module:** `src/auth/mtls.rs` per architecture

### HttpClient Signature Change

Current: `HttpClient::new(insecure_tls: bool, ca_bundle: Option<&str>) -> Result<Self, String>`

After: `HttpClient::new(insecure_tls: bool, ca_bundle: Option<&str>, client_cert: Option<&str>, client_key: Option<&str>) -> Result<Self, String>`

When `client_cert` and `client_key` are provided:
```rust
// Load cert chain
let cert_data = std::fs::read(cert_path)?;
let certs: Vec<CertificateDer> = rustls_pemfile::certs(&mut &cert_data[..]).collect::<Result<_>>()?;

// Load private key
let key_data = std::fs::read(key_path)?;
let key = rustls_pemfile::private_key(&mut &key_data[..])?.ok_or("no private key found")?;

// Build config with client auth
let config = rustls::ClientConfig::builder()
    .with_root_certificates(root_store)
    .with_client_auth_cert(certs, key)?;
```

### MtlsAuthProvider Design

```rust
#[derive(Debug)]
pub struct MtlsAuthProvider {
    pub client_cert_path: String,
    pub client_key_path: String,
}

impl AuthProvider for MtlsAuthProvider {
    fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String> {
        // mTLS is configured at TLS layer, not per-request
        Ok(request)
    }
}
```

The provider stores paths so the HttpClient creation flow can access them. The factory creates the provider, and main.rs passes the paths to HttpClient.

### Integration Flow

In main.rs, after creating auth provider via factory:
1. If auth is mTLS, extract cert/key paths from provider
2. Pass paths to `HttpClient::new()`
3. For non-mTLS auth, pass `None` for cert/key

### Test Fixtures

Need test cert + key PEM files. Generate via:
```bash
openssl req -x509 -newkey rsa:2048 -keyout test-client.key -out test-client.pem -days 365 -nodes -subj "/CN=Test Client"
```

Already have `tests/fixtures/test-ca.pem` from Story 2.1.

### Previous Story Intelligence

- `HttpClient::new()` already handles insecure TLS and custom CA bundle
- `build_ca_bundle_config()` creates a `RootCertStore` — can be reused for mTLS + CA bundle combo
- `rustls_pemfile` already in Cargo.toml (v2)
- Factory pattern: `create_auth_provider()` returns `Box<dyn AuthProvider>`

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Authentication & Security] — mTLS via rustls client certificate
- [Source: _bmad-output/planning-artifacts/epics.md#Story 2.5] — Acceptance criteria

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Refactored `HttpClient::new()` from 2 params to 4 (added client_cert, client_key)
- Extracted `build_root_store()` to handle both default webpki roots and custom CA bundles
- `load_client_identity()` loads PEM cert chain + private key via rustls_pemfile
- Added `webpki-roots = "0.26"` as direct dep (was only transitive before refactor)
- `MtlsAuthProvider` validates file existence at construction, `apply()` is no-op
- main.rs: `extract_mtls_paths()` extracts paths from global auth config, `create_http_client()` passes them
- All 5 AuthConfig variants now fully implemented in factory (no more "not yet implemented")
- Test fixtures: test-client.pem and test-client.key generated via openssl
- Updated all existing http_test.rs calls from 2-param to 4-param signature
- 8 new tests (104 total)

### File List

- `src/auth/mtls.rs` (new — MtlsAuthProvider with file validation)
- `src/auth/mod.rs` (modified — added mtls module, factory handles Mtls variant)
- `src/http/mod.rs` (modified — extended for mTLS, refactored root store building)
- `src/main.rs` (modified — extract_mtls_paths, create_http_client helpers)
- `Cargo.toml` (modified — added webpki-roots dependency)
- `tests/http_test.rs` (modified — updated all calls to 4-param, 6 new mTLS tests)
- `tests/fixtures/test-client.pem` (new — test client certificate)
- `tests/fixtures/test-client.key` (new — test client private key)
- `CHANGELOG.md` (modified — mTLS entries)
