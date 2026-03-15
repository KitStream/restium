---
stepsCompleted:
  - 1
  - 2
  - 3
  - 4
  - 5
  - 6
  - 7
  - 8
status: 'complete'
completedAt: '2026-03-14'
inputDocuments:
  - _bmad-output/planning-artifacts/prd.md
workflowType: 'architecture'
project_name: 'restium'
user_name: 'Mikkel Damsgaard'
date: '2026-03-14'
---

# Architecture Decision Document

_This document builds collaboratively through step-by-step discovery. Sections are appended as we work through each architectural decision together._

## Project Context Analysis

### Requirements Overview

**Functional Requirements:**
38 FRs across 7 capability areas. The architectural core is a declarative reconciliation engine: parse YAML spec → build dependency graph → resolve topological order → discover actual state → compute diffs → execute minimum operations. Secondary concerns include pluggable authentication (5 strategies), TLS/mTLS support, structured logging with secret redaction, and distroless container packaging.

**Non-Functional Requirements:**
14 NFRs driving architecture decisions:
- Zero-CVE container (static binary, scratch/distroless base)
- Deterministic, idempotent reconciliation
- Automated CI/CD with release-on-tag (Initium model)
- Image size under 10MB
- Secret values never in logs

**Scale & Complexity:**

- Primary domain: CLI / systems tooling (Rust)
- Complexity level: Low-medium
- Estimated architectural components: 6-8 (config parser, dependency graph, reconciliation engine, HTTP client, auth providers, CLI framework, logging, container build)

### Technical Constraints & Dependencies

- **Static binary required** — must compile to a standalone executable with no dynamic linking for scratch container support
- **Initium CLI conventions** — subcommand architecture, `--spec` flag, `RESTIUM_*` env vars, `--json` / `--sidecar` flags
- **Bootstrapping semantics** — not a full lifecycle manager. No automatic deletion of resources absent from spec. Explicit delete markers only.
- **No persistent state in MVP** — reconciliation is stateless; desired state comes from spec, actual state discovered from API each run

### Cross-Cutting Concerns Identified

- **Secret redaction** — must be enforced at the logging layer, preventing any auth credential from appearing in output regardless of log level or error context
- **Auth abstraction** — 5 auth strategies (bearer, basic, API key, OIDC, mTLS) need a unified interface that the HTTP client consumes without coupling to specific implementations
- **Dependency ordering** — affects reconciliation execution, error reporting (which resource failed in what order), and reference resolution
- **Error context propagation** — every error must carry resource name, HTTP method, endpoint, and status code through the entire call stack

## Starter Template Evaluation

### Primary Technology Domain

Rust CLI tool for infrastructure automation, following Initium project conventions from the Kitstream organization.

### Starter Options Considered

**Option 1: Clone and modify Initium structure**
Use Initium as the structural template — same Cargo.toml patterns, same build profile, same CI/CD pipeline, same container strategy. Strip out Initium-specific functionality (wait-for, seed, render, fetch) and replace with Restium's reconciliation engine.

**Option 2: `cargo init` from scratch**
Start with a bare `cargo init` and add dependencies manually. Simpler start but requires recreating CI/CD, Dockerfile, release pipeline, cross-compilation setup from scratch.

**Option 3: Public Rust CLI template (`cargo-generate`)**
Use a community template. Provides generic CLI scaffolding but won't include Kitstream-specific patterns (CI/CD, container build, release automation).

### Selected Starter: Initium as structural template

**Rationale for Selection:**
Initium already embodies every convention Restium should follow: `clap` with derive + env, `ureq` + `rustls` for HTTP, `serde` for serialization, musl cross-compilation, scratch containers, optimized release profile, and Kitstream CI/CD patterns. Reusing this structure ensures consistency across the organization and eliminates setup decisions.

**Initialization Approach:**
```bash
cargo init restium
# Then align Cargo.toml, Dockerfile, CI/CD, and Makefile with Initium patterns
```

**Architectural Decisions Provided by Starter:**

**Language & Runtime:**
- Rust 2021 edition, minimum rust-version 1.88
- Fully synchronous (no async runtime) — simpler code, smaller binary
- Static linking via musl targets

**CLI Framework:**
- `clap` v4 with `derive` and `env` features
- Derive macros for subcommand definitions
- `env` feature for automatic `RESTIUM_*` environment variable support

**HTTP Client:**
- `ureq` v2 — synchronous HTTP client, minimal footprint
- `rustls` v0.23 for TLS — no OpenSSL dependency, enables scratch containers
- No default features on `ureq` to minimize binary size

**Serialization:**
- `serde` v1 with derive
- `serde_yaml` v0.9 for spec parsing
- `serde_json` v1 for API request/response bodies

**Build Tooling:**
- Release profile: `opt-level = "z"`, LTO, single codegen unit, stripped, panic=abort
- Cross-compilation: `cargo-zigbuild` for `x86_64-unknown-linux-musl` + `aarch64-unknown-linux-musl`
- `Makefile` for build orchestration

**Container Strategy:**
- Multi-stage Dockerfile
- `FROM scratch` production image
- Multi-arch (amd64 + arm64)
- Target image size ~5MB

**CI/CD:**
- GitHub Actions workflows (following Initium release model)
- Automated release on version tag

**Note:** Project initialization using this approach should be the first implementation story.

## Core Architectural Decisions

### Decision Priority Analysis

**Critical Decisions (Block Implementation):**
- Error handling strategy: plain `Result<(), String>` (Initium pattern)
- Logging: custom Logger with built-in redaction (Initium pattern)
- Auth provider trait abstraction
- Dependency graph: `petgraph` for topological sort
- State comparison: custom unordered JSON comparison

**Important Decisions (Shape Architecture):**
- OIDC: minimal custom client_credentials implementation
- YAML schema: generate JSON Schema artifact from serde types for external consumers

**Deferred Decisions (Post-MVP):**
- State persistence format (Phase 2)
- Plugin system architecture (Phase 3)

### Error Handling

- **Decision:** Plain `Result<(), String>` with `.map_err()` for context chaining
- **Rationale:** Follows Initium pattern exactly. Zero additional dependencies. Errors propagate as formatted strings with context. `main()` catches errors, logs via `Logger::error()`, and exits with code 1.
- **Affects:** All modules — every function returns `Result<(), String>`

### Logging

- **Decision:** Custom `Logger` struct, ported from Initium's `logging.rs`
- **Rationale:** Initium's logger already provides everything Restium needs: JSON/text modes, level filtering, key-value pairs, thread safety, and built-in secret redaction. Zero external dependencies.
- **Key features:**
  - `--json` flag toggles JSON structured output
  - Key-value pairs on every log line (resource name, HTTP method, endpoint, status code)
  - `SENSITIVE_KEYS` redaction list extended for Restium's auth patterns
  - Writes to stderr (stdout reserved for future structured output)
- **Affects:** All modules — Logger passed by reference throughout

### Authentication & Security

- **Decision:** `AuthProvider` trait with implementations for bearer, basic, API key, OIDC, mTLS
- **Pattern:**
  ```rust
  trait AuthProvider {
      fn apply(&self, request: ureq::Request) -> Result<ureq::Request, String>;
  }
  ```
- **OIDC:** Minimal custom implementation of OAuth2 client_credentials grant — POST to token endpoint, parse access token from JSON response, no external OIDC crate
- **mTLS:** Via `rustls` client certificate configuration
- **Rationale:** Auth strategies are simple enough that a trait + 5 implementations keeps dependencies minimal. OIDC client_credentials is a single HTTP POST — no need for a full OAuth2 library.
- **Affects:** HTTP client module, config parsing

### Dependency Graph

- **Decision:** `petgraph` crate for directed graph and topological sort
- **Rationale:** Standard Rust graph library, well-maintained, provides `toposort()` out of the box with cycle detection. Avoids reimplementing graph algorithms.
- **Affects:** Reconciliation engine, reference resolution

### State Comparison

- **Decision:** Custom unordered JSON value comparison
- **Rationale:** API responses may return fields in different order than sent. Standard `serde_json::Value` equality is order-sensitive for objects but order-sensitive for arrays too. We need object-key-order-independent comparison while preserving array order sensitivity. Minimal custom implementation.
- **Affects:** Reconciliation diff calculation

### YAML Schema Artifact

- **Decision:** Generate JSON Schema from serde types as a documentation artifact
- **Rationale:** Not used for runtime validation (serde handles that), but published as a reference for users and AI agents building spec files. Can be generated at build time or as a CI artifact.
- **Affects:** CI pipeline, documentation

### Infrastructure & Deployment

- **Decision:** Follow Initium patterns exactly
- **CI/CD:** GitHub Actions, same workflow structure as Initium
- **Container:** Multi-stage Dockerfile, `FROM scratch`, cargo-zigbuild for musl cross-compilation
- **Release:** Automated on version tag — build, push GHCR, publish crates.io
- **Rationale:** Proven patterns, organizational consistency
- **Affects:** CI/CD configuration, Dockerfile, Makefile

### Decision Impact Analysis

**Implementation Sequence:**
1. Project scaffold (Cargo.toml, Makefile, Dockerfile, CI from Initium)
2. Logger (port from Initium, extend SENSITIVE_KEYS)
3. Config parsing (serde YAML types, clap CLI)
4. Auth providers (trait + implementations)
5. HTTP client wrapper (ureq + auth + TLS)
6. Dependency graph (petgraph, topological sort, cycle detection)
7. Reconciliation engine (state discovery, diff, execute)
8. Reference resolution (template substitution in payloads)

**Cross-Component Dependencies:**
- Logger is foundational — needed by all other components
- Auth providers depend on config parsing (credentials from env vars)
- HTTP client depends on auth providers and logger
- Reconciliation engine depends on HTTP client, dependency graph, and reference resolution
- Reference resolution depends on output extraction from HTTP responses

## Implementation Patterns & Consistency Rules

### Naming Patterns

**YAML Spec Keys (User-Facing):**
- `snake_case` for all spec keys: `base_url`, `depends_on`, `api_key`, `insecure_tls`
- Resource names: `snake_case` identifiers: `netbird_network`, `access_policy_monitoring`
- Reference syntax: `${resource_name.output.field_name}`

**Rust Code:**
- Standard Rust conventions enforced by `rustfmt` and `clippy`
- `snake_case` for functions, variables, modules
- `PascalCase` for types, traits, enums
- `SCREAMING_SNAKE_CASE` for constants
- No deviations — `cargo fmt` and `cargo clippy` are law

**JSON API Interaction:**
- Send/receive JSON as-is from target APIs — Restium doesn't impose naming on external APIs
- Internal JSON comparison is key-order-independent

**Log Key-Value Conventions:**
Consistent keys across all log lines:

| Key | Usage | Example |
|-----|-------|---------|
| `resource` | Resource name from spec | `netbird_network` |
| `action` | Operation being performed | `create`, `update`, `delete`, `skip` |
| `method` | HTTP method | `POST`, `GET`, `PUT`, `DELETE` |
| `endpoint` | Full URL called | `https://api.netbird.io/api/networks` |
| `status` | HTTP response status code | `201`, `403`, `500` |
| `reason` | Human-readable context | `already exists`, `token expired` |

### Structure Patterns

**Module Organization (directory style, ready to grow):**
```
src/
├── main.rs              # CLI parsing (clap), entry point
├── logging/
│   └── mod.rs           # Logger struct, redaction, levels
├── config/
│   ├── mod.rs           # Config types, YAML parsing
│   └── validation.rs    # Schema validation, reference checking
├── auth/
│   ├── mod.rs           # AuthProvider trait, provider selection
│   ├── bearer.rs
│   ├── basic.rs
│   ├── api_key.rs
│   ├── oidc.rs
│   └── mtls.rs
├── http/
│   └── mod.rs           # HTTP client wrapper, request building
├── graph/
│   └── mod.rs           # Dependency graph, topological sort, cycle detection
├── reconcile/
│   ├── mod.rs           # Reconciliation engine orchestration
│   ├── state.rs         # State discovery (GET current state)
│   ├── diff.rs          # Unordered JSON comparison
│   └── execute.rs       # Operation execution (create/update/delete)
└── reference/
    └── mod.rs           # Template substitution, output extraction
```

**Test Organization:**
- All tests in `tests/` directory — no inline `#[cfg(test)]` modules
- Unit-style tests: `tests/config_test.rs`, `tests/graph_test.rs`, `tests/diff_test.rs`
- Integration/e2e tests: `tests/e2e/` directory with mock HTTP server
- Test helpers: `tests/common/mod.rs` for shared fixtures and utilities

```
tests/
├── common/
│   └── mod.rs           # Shared test utilities, mock server setup
├── config_test.rs       # Config parsing and validation tests
├── auth_test.rs         # Auth provider tests
├── graph_test.rs        # Dependency graph and cycle detection tests
├── diff_test.rs         # JSON comparison tests
├── reference_test.rs    # Template substitution tests
└── e2e/
    ├── reconcile_test.rs  # Full reconciliation against mock API
    └── cli_test.rs        # CLI argument parsing and exit code tests
```

### Error Message Patterns

**Format:** `"Failed to {action} resource '{resource}': {status_code} {status_text} on {method} {endpoint} — {hint}"`

**Examples:**
- `"Failed to create resource 'netbird_network': 403 Forbidden on POST /api/networks — check authentication token permissions"`
- `"Failed to read resource 'access_policy': 404 Not Found on GET /api/policies/abc123 — resource may not exist yet"`
- `"Failed to resolve reference '${netbird_network.output.id}': resource 'netbird_network' has not been processed yet"`

**Rules:**
- Always include resource name, HTTP method, endpoint, and status code
- End with an actionable hint after `—` dash
- Never include raw response bodies in error messages (may contain secrets)
- Config/parsing errors include file path and context: `"Invalid spec file 'config.yaml': unknown field 'bse_url' at line 5, did you mean 'base_url'?"`

### Process Patterns

**Function signatures:**
- All fallible functions return `Result<T, String>`
- Use `.map_err(|e| format!("context: {}", e))` for error wrapping
- Logger is passed as `&Logger` parameter, not stored globally

**Resource processing order:**
1. Parse and validate spec
2. Build dependency graph
3. Topological sort (fail on cycles)
4. For each resource in order: discover state → compute diff → execute action → extract outputs
5. Log each action with consistent key-value pairs

**Exit codes:**
- `0` — all resources reconciled successfully
- `1` — one or more resources failed
- `2` — spec validation error (bad YAML, broken references, cycles)

### Enforcement Guidelines

**All AI Agents MUST:**
- Run `cargo fmt` before committing
- Run `cargo clippy -- -D warnings` with zero warnings
- Place all tests in `tests/` directory, never inline
- Use the log key-value conventions table for all log output
- Follow the error message format pattern exactly
- Use directory-style modules (`mod.rs`) for all new modules

**Anti-Patterns (forbidden):**
- `unwrap()` or `expect()` in non-test code — always propagate errors
- `println!()` or `eprintln!()` — always use the Logger
- Hardcoded URLs or credentials — always from config/env
- `#[allow(clippy::...)]` without a comment explaining why

## Project Structure & Boundaries

### Complete Project Directory Structure

```
restium/
├── .github/
│   └── workflows/
│       ├── ci.yml                # PR checks: fmt, clippy, test, e2e
│       └── release.yml           # Tag-triggered: build, GHCR push, crates.io publish
├── charts/
│   └── restium/
│       ├── Chart.yaml
│       ├── values.yaml
│       └── templates/
│           ├── job.yaml          # K8s Job template
│           └── configmap.yaml    # Spec file mount
├── examples/
│   ├── netbird.yaml              # Real-world Netbird bootstrapping example (README demo)
│   ├── keycloak.yaml             # Keycloak realm/client setup example
│   └── simple.yaml               # Minimal example for getting started
├── src/
│   ├── main.rs                   # CLI parsing (clap), entry point, sidecar loop
│   ├── logging/
│   │   └── mod.rs                # Logger struct, redaction, levels (ported from Initium)
│   ├── config/
│   │   ├── mod.rs                # Top-level Config, ResourceSpec, GlobalConfig types
│   │   └── validation.rs         # Reference validation, dependency graph checks
│   ├── auth/
│   │   ├── mod.rs                # AuthProvider trait, provider factory
│   │   ├── bearer.rs             # Bearer token auth
│   │   ├── basic.rs              # Basic auth (username/password)
│   │   ├── api_key.rs            # API key (header or query param)
│   │   ├── oidc.rs               # Minimal OAuth2 client_credentials
│   │   └── mtls.rs               # Mutual TLS client certificate
│   ├── http/
│   │   └── mod.rs                # ureq client wrapper, TLS config, request building
│   ├── graph/
│   │   └── mod.rs                # petgraph DAG, topological sort, cycle detection
│   ├── reconcile/
│   │   ├── mod.rs                # Reconciliation engine orchestration
│   │   ├── state.rs              # State discovery (GET current state from API)
│   │   ├── diff.rs               # Unordered JSON comparison
│   │   └── execute.rs            # Operation execution (create/update/delete)
│   └── reference/
│       └── mod.rs                # ${resource.output.field} substitution, output extraction
├── tests/
│   ├── common/
│   │   └── mod.rs                # Shared test utilities, mock HTTP server setup
│   ├── config_test.rs            # YAML parsing, global config inheritance, validation errors
│   ├── auth_test.rs              # Each auth provider, credential from env vars
│   ├── graph_test.rs             # Topological sort, cycle detection, depends_on + implicit refs
│   ├── diff_test.rs              # Unordered object comparison, array ordering, nested structures
│   ├── reference_test.rs         # Template substitution, missing reference errors
│   └── e2e/
│       ├── reconcile_test.rs     # Full reconciliation against mock API server
│       └── cli_test.rs           # CLI args, exit codes, --json output, --sidecar behavior
├── Cargo.toml                    # Dependencies, features, release profile (aligned with Initium)
├── Cargo.lock
├── Makefile                      # Build orchestration: fmt, clippy, test, build, cross-compile
├── Dockerfile                    # Multi-stage: builder + FROM scratch production image
├── .gitignore
├── LICENSE                       # Apache-2.0 (matching Initium)
├── CHANGELOG.md
└── README.md                     # Value prop, quick start, Netbird example, security posture
```

### Architectural Boundaries

**Module Boundaries:**

| Module | Responsibility | Depends On | Exposes |
|--------|---------------|------------|---------|
| `main` | CLI parsing, orchestration, exit codes | all modules | entry point |
| `logging` | Structured logging, secret redaction | none | `Logger` struct |
| `config` | YAML parsing, type definitions, validation | `logging` | `Config`, `ResourceSpec`, `GlobalConfig` |
| `auth` | Authentication strategies | `logging`, `http` (ureq types) | `AuthProvider` trait + implementations |
| `http` | HTTP client wrapper, TLS setup | `logging`, `auth` | `HttpClient` struct |
| `graph` | Dependency DAG, topological sort | `config` (resource refs) | sorted execution order, cycle errors |
| `reconcile` | State discovery, diffing, execution | `logging`, `http`, `graph`, `reference` | reconciliation results |
| `reference` | Template substitution, output extraction | `config` | resolved payloads, extracted outputs |

**Key boundary rules:**
- `logging` has zero dependencies on other Restium modules — it's the foundation
- `config` depends only on `logging` — it defines types that other modules consume
- `auth` and `http` form a pair — auth providers are injected into the HTTP client
- `reconcile` is the top-level orchestrator — it coordinates all other modules
- No module reaches into another module's internals — communicate via public types

### Requirements to Structure Mapping

**FR Category → Module Mapping:**

| FR Category | Primary Module | Supporting Modules |
|-------------|---------------|-------------------|
| Configuration & Parsing (FR1-FR6) | `config/` | `graph/` (validation) |
| Authentication & TLS (FR7-FR14) | `auth/` | `http/` (TLS config) |
| Reconciliation (FR15-FR22) | `reconcile/` | `http/`, `graph/`, `reference/` |
| Output Extraction & References (FR23-FR25) | `reference/` | `config/` |
| CLI Interface (FR26-FR30) | `main.rs` | `logging/` |
| Error Handling & Observability (FR31-FR34) | `logging/` | all modules |
| Packaging & Distribution (FR35-FR38) | `Dockerfile`, `Makefile`, `.github/` | — |

### Data Flow

```
spec.yaml → config/ (parse) → graph/ (sort) → reconcile/ (orchestrate)
                                                    │
                                    ┌───────────────┼───────────────┐
                                    ▼               ▼               ▼
                               state.rs         diff.rs        execute.rs
                            (GET actual)    (compare)      (POST/PUT/DELETE)
                                    │               │               │
                                    └───────┬───────┘               │
                                            ▼                       ▼
                                    reference/ (resolve refs)   http/ (send request)
                                                                    │
                                                                auth/ (apply credentials)
```

### Development Workflow

**Local development:**
```bash
make fmt        # cargo fmt
make lint       # cargo clippy -- -D warnings
make test       # cargo test (runs tests/ directory)
make build      # cargo build --release
make cross      # cargo zigbuild for musl targets
make docker     # docker build multi-arch
```

**CI pipeline (on PR):**
`fmt check` → `clippy` → `unit tests` → `e2e tests` → pass/fail

**Release pipeline (on tag):**
`cross-compile` → `docker build` → `push GHCR` → `publish crates.io`

## Architecture Validation Results

### Coherence Validation ✅

**Decision Compatibility:** All technology choices (clap, ureq, rustls, serde, petgraph) are compatible, support static musl linking, and have no version conflicts. Synchronous runtime eliminates async complexity.

**Pattern Consistency:** snake_case naming throughout, directory-style modules, Result<T, String> error handling, and Logger dependency injection are consistent across all components.

**Structure Alignment:** Module dependency graph is acyclic. Every module maps to one FR category. Test structure mirrors source structure.

### Requirements Coverage ✅

**Functional Requirements:** All 38 FRs mapped to specific modules with no gaps.

**Non-Functional Requirements:** All 14 NFRs addressed by architectural decisions (scratch container, secret redaction, CI pipelines, release automation, deterministic reconciliation).

### Implementation Readiness ✅

**Decision Completeness:** All critical decisions documented with specific crate versions. Initium source code reviewed for error handling and logging patterns.

**Structure Completeness:** Full project tree defined with every file and directory. Module boundaries and dependency graph documented.

**Pattern Completeness:** Naming, structure, error, logging, and process patterns all specified with concrete examples and anti-patterns.

### Gap Analysis Results

**Investigation Items (non-blocking):**
- Verify `ureq` v2 + `rustls` supports mTLS client certificate presentation. Fallback: configure `rustls::ClientConfig` directly with client cert/key and pass to `ureq::AgentBuilder`.

**No critical or important gaps found.**

### Architecture Completeness Checklist

**✅ Requirements Analysis**
- [x] Project context thoroughly analyzed
- [x] Scale and complexity assessed
- [x] Technical constraints identified
- [x] Cross-cutting concerns mapped

**✅ Architectural Decisions**
- [x] Critical decisions documented with versions
- [x] Technology stack fully specified
- [x] Integration patterns defined
- [x] Error handling and logging patterns established

**✅ Implementation Patterns**
- [x] Naming conventions established
- [x] Structure patterns defined
- [x] Error message format specified
- [x] Process patterns documented
- [x] Anti-patterns listed

**✅ Project Structure**
- [x] Complete directory structure defined
- [x] Component boundaries established
- [x] FR-to-module mapping complete
- [x] Data flow documented

### Architecture Readiness Assessment

**Overall Status:** READY FOR IMPLEMENTATION

**Confidence Level:** High

**Key Strengths:**
- Tight alignment with proven Initium patterns — reduces risk and setup decisions
- Minimal dependency footprint — fewer things to break
- Clear module boundaries with acyclic dependency graph
- Every FR traceable to a specific module

**Areas for Future Enhancement:**
- Plugin architecture (Phase 3) — not needed yet, but module boundaries support future extraction
- State persistence (Phase 2) — will likely add a `state/` module when needed
- mTLS implementation details — needs investigation during auth module development

### Implementation Handoff

**AI Agent Guidelines:**
- Follow all architectural decisions exactly as documented
- Use implementation patterns consistently across all components
- Respect project structure and module boundaries
- Refer to this document for all architectural questions
- Port Initium's `logging.rs` as the first module after project scaffold

**First Implementation Priority:**
1. `cargo init restium` — scaffold with Initium-aligned Cargo.toml
2. Port `logging/mod.rs` from Initium
3. Define `config/` types with serde
4. Build outward from there following the implementation sequence in Core Architectural Decisions
