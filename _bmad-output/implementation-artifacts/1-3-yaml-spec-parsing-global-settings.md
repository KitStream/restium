# Story 1.3: YAML Spec Parsing & Global Settings

Status: done

## Story

As a platform engineer,
I want to define REST resources and global settings in a YAML spec file,
so that my infrastructure configuration is declarative and readable.

## Acceptance Criteria

1. **Given** a YAML spec file with a `global` section defining `base_url` and `default_headers`, **When** parsed, **Then** global settings are loaded and available for resource processing.

2. **Given** a YAML spec file with resource definitions containing `name`, `endpoint`, `method`, and `payload`, **When** parsed, **Then** each resource is loaded into typed Rust structs with all fields accessible.

3. **Given** a resource that does not specify `base_url` or headers, **When** processed, **Then** it inherits the global settings.

4. **Given** a resource that specifies its own `base_url` or headers, **When** processed, **Then** the per-resource values override the global settings.

5. **Given** a YAML spec file with `depends_on` fields on resources, **When** parsed, **Then** the explicit dependency relationships are captured in the resource definitions.

6. **Given** a YAML spec file with a structured payload containing nested objects and arrays, **When** parsed and serialized to JSON, **Then** the structure is preserved faithfully.

7. **Given** a YAML file with syntax errors or unknown fields, **When** parsed, **Then** a clear error message with context (line number or field name) is returned and the process exits with code 2.

**Covers:** FR1, FR2, FR3, FR5, FR6 (partially)

## Tasks / Subtasks

- [x] Task 1: Create `src/config/mod.rs` with spec types (AC: #1, #2, #5)
  - [x] Create `src/config/` directory with `mod.rs`
  - [x] Define `SpecFile` struct with `global` and `resources` fields, `#[serde(deny_unknown_fields)]`
  - [x] Define `GlobalConfig` struct with `base_url`, `default_headers`, `auth`
  - [x] Define `ResourceSpec` struct with all fields (name, endpoint, method, payload, headers, base_url, depends_on, read_endpoint, outputs, action, auth)
  - [x] Define `AuthConfig` tagged enum (bearer, basic, api_key, oidc, mtls)
  - [x] Add `pub mod config;` to `src/lib.rs`
  - [x] `#[serde(deny_unknown_fields)]` on SpecFile and GlobalConfig

- [x] Task 2: Implement spec file loading (AC: #1, #2, #7)
  - [x] `SpecFile::load(path)` reads and parses YAML
  - [x] IO and parse errors mapped with file path context
  - [x] Returns `Result<SpecFile, String>`

- [x] Task 3: Implement global settings inheritance (AC: #3, #4)
  - [x] `effective_base_url()` with lifetime annotation for borrowing from either self or global
  - [x] `effective_headers()` merges global + resource headers
  - [x] `effective_method()` defaults to "POST"

- [x] Task 4: Implement payload preservation (AC: #6)
  - [x] `serde_json::Value` for payload — preserves nested objects, arrays, mixed types

- [x] Task 5: Integrate config loading into CLI (AC: #7)
  - [x] Both `validate` and `reconcile` load spec and log resource count
  - [x] Parse errors return exit code 2

- [x] Task 6: Write config parsing tests (AC: #1, #2, #3, #4, #5, #6, #7)
  - [x] 24 tests in `tests/config_test.rs` covering all acceptance criteria

- [x] Task 7: Write e2e CLI integration tests (AC: #7)
  - [x] 3 new e2e tests: resource count, invalid YAML, JSON mode with resources

- [x] Task 8: Update CHANGELOG.md
  - [x] Added entries for spec parsing, global settings, payload support, auth types

- [x] Task 9: Validate full pipeline
  - [x] `cargo fmt` clean
  - [x] `cargo clippy -- -D warnings` zero warnings
  - [x] `cargo test` — all 55 tests pass (13 e2e + 24 config + 18 logging)
  - [x] `cargo build --release` — binary produced

## Dev Notes

### Architecture Compliance

- **Module:** `src/config/mod.rs` — directory-style module as per architecture
- **Dependencies:** config depends only on `logging` (for future use) and serde
- **Exposes:** `SpecFile`, `GlobalConfig`, `ResourceSpec`, `AuthConfig` — public types consumed by other modules
- **Error handling:** `Result<T, String>` with `.map_err()` for context
- **No unwrap/expect:** All parsing errors propagated with context
- **deny_unknown_fields:** Use on `SpecFile` and `GlobalConfig` to catch typos (FR6)
- **Test location:** `tests/config_test.rs` — no inline tests

### YAML Spec Format

Based on the PRD and architecture, the spec file format:

```yaml
global:
  base_url: "https://api.example.com"
  default_headers:
    Content-Type: "application/json"
    Accept: "application/json"
  auth:
    type: bearer
    token_env: API_TOKEN

resources:
  - name: netbird_network
    endpoint: /api/networks
    method: POST
    payload:
      name: "internal-network"
      description: "Internal network for services"
    depends_on: []
    outputs:
      id: "id"

  - name: netbird_route
    endpoint: /api/routes
    method: POST
    base_url: "https://other-api.example.com"
    headers:
      X-Custom: "value"
    payload:
      network_id: "${netbird_network.output.id}"
      cidr: "10.0.0.0/24"
    depends_on:
      - netbird_network
    read_endpoint: /api/routes/${netbird_route.output.id}
```

### AuthConfig Placeholder

Story 1.3 defines the `AuthConfig` type structure but does NOT implement auth logic. Auth implementation is Epic 2 (Stories 2.1-2.5). The struct should capture what auth type and which env vars to use:

```rust
#[derive(Debug, Deserialize, Serialize, Clone)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthConfig {
    Bearer { token_env: String },
    Basic { username_env: String, password_env: String },
    ApiKey { key_env: String, header_name: Option<String>, query_param: Option<String> },
    Oidc { token_url: String, client_id_env: String, client_secret_env: String, scope: Option<String> },
    Mtls { client_cert_path: String, client_key_path: String },
}
```

### Payload Handling

The `payload` field uses `serde_json::Value` which serde_yaml can deserialize into. This preserves:
- Nested objects
- Arrays (order preserved)
- Mixed types (strings, numbers, booleans, null)
- References like `${resource.output.field}` as plain strings (resolved later by the reference module)

### Global Settings Inheritance Rules

1. `base_url`: resource-level overrides global. If neither set, full URL must be in `endpoint`.
2. `default_headers`: global headers are the base, resource headers merge on top (resource wins on key conflict).
3. `auth`: resource-level auth overrides global auth entirely (no merging).
4. `method`: defaults to `"POST"` if not specified on resource.

### Previous Story Intelligence

**Story 1.1:**
- `main.rs` uses `execute(command, &logger)` pattern
- CLI already parses `--spec` path and checks file existence
- Exit codes: 0 success, 1 runtime, 2 validation/input

**Story 1.2:**
- `src/lib.rs` exists and exports `pub mod logging;`
- Logger available via `use restium::logging::Logger;`
- Logger passed as `&Logger` to functions
- Test structure: `tests/cli_tests.rs` (e2e module), `tests/logging_test.rs`
- `format_line()` public method on Logger for testing

### Integration with main.rs

Current `execute()` function:
```rust
fn execute(command: Commands, logger: &Logger) -> Result<(), (u8, String)> {
    match command {
        Commands::Reconcile { spec } => {
            check_spec_exists(&spec)?;
            logger.info("Reconciliation complete (no resources defined)", &[]);
            Ok(())
        }
        Commands::Validate { spec } => {
            check_spec_exists(&spec)?;
            logger.info("Validation passed", &[]);
            Ok(())
        }
    }
}
```

After this story, it should load the spec and report results:
```rust
Commands::Validate { spec } => {
    check_spec_exists(&spec)?;
    let spec_file = SpecFile::load(&spec).map_err(|e| (2u8, e))?;
    let count = spec_file.resources.len();
    logger.info("Validation passed", &[("resources", &count.to_string())]);
    Ok(())
}
```

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Structure Patterns] — config/ module with mod.rs and validation.rs
- [Source: _bmad-output/planning-artifacts/architecture.md#Architectural Boundaries] — config exposes Config, ResourceSpec, GlobalConfig
- [Source: _bmad-output/planning-artifacts/architecture.md#Naming Patterns] — snake_case YAML keys, reference syntax
- [Source: _bmad-output/planning-artifacts/epics.md#Story 1.3] — Acceptance criteria, FR coverage
- [Source: _bmad-output/planning-artifacts/prd.md#Configuration & Parsing] — FR1-FR6

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Created `src/config/mod.rs` with `SpecFile`, `GlobalConfig`, `ResourceSpec`, `AuthConfig` types
- `AuthConfig` is a tagged enum (`#[serde(tag = "type")]`) supporting 5 auth strategies — types only, no auth logic
- `SpecFile` and `GlobalConfig` use `#[serde(deny_unknown_fields)]` to catch YAML typos at parse time
- `effective_base_url()` required explicit lifetime annotation `<'a>` to borrow from either `&self` or `&global`
- Payload uses `serde_json::Value` — serde_yaml deserializes YAML nested structures directly into JSON values
- `main.rs` refactored: both commands now load spec and log resource count
- 23 config tests + 3 new e2e tests = 26 new tests (53 total across all test files)
- All pipeline checks pass: fmt, clippy, test, release build
- Code review fixes: improved auth config tests to verify enum variants and field values, added resource-level unknown field test

### File List

- `src/config/mod.rs` (new — SpecFile, GlobalConfig, ResourceSpec, AuthConfig types + loading + inheritance)
- `src/lib.rs` (modified — added `pub mod config;`)
- `src/main.rs` (modified — integrated SpecFile::load into validate/reconcile commands)
- `tests/config_test.rs` (new — 23 config parsing and inheritance tests)
- `tests/e2e/cli_test.rs` (modified — 3 new e2e tests for spec loading)
- `CHANGELOG.md` (modified — added spec parsing entries)
