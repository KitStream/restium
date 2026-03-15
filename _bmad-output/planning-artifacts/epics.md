---
stepsCompleted:
  - step-01-validate-prerequisites
  - step-02-design-epics
  - step-03-create-stories
  - step-04-final-validation
inputDocuments:
  - _bmad-output/planning-artifacts/prd.md
  - _bmad-output/planning-artifacts/architecture.md
---

# Restium - Epic Breakdown

## Overview

This document provides the complete epic and story breakdown for Restium, decomposing the requirements from the PRD and Architecture into implementable stories.

## Requirements Inventory

### Functional Requirements

- FR1: User can define REST resources declaratively in a single YAML spec file
- FR2: User can specify resource endpoints, HTTP methods, and structured YAML payloads per resource
- FR3: User can define global settings (base URL, default headers) that apply to all resources unless overridden
- FR4: User can define parameterized references between resources using `${resource_name.output.field}` syntax
- FR5: User can define explicit ordering constraints between resources via `depends_on`
- FR6: System validates spec file schema, references, and dependency graph on load and reports all errors with context
- FR7: User can configure bearer token authentication for API endpoints
- FR8: User can configure basic auth (username/password) for API endpoints
- FR9: User can configure API key authentication for API endpoints
- FR10: User can supply authentication credentials via environment variables, never in spec files
- FR11: User can configure OIDC/OAuth2 client credentials authentication for API endpoints
- FR12: User can configure mutual TLS (mTLS) authentication with client certificates for API endpoints
- FR13: System verifies TLS certificates by default and requires explicit `--insecure-tls` opt-in to skip verification
- FR14: User can specify a custom CA bundle for connecting to APIs with internal/self-signed certificates
- FR15: System can discover current state of resources via GET requests to configured read endpoints
- FR16: System can compute diff between desired state (spec) and actual state (API) per resource
- FR17: System can create resources that exist in spec but not in the API
- FR18: System can update resources where desired state differs from actual state
- FR19: User can mark specific resources for explicit deletion to clean up previously auto-created objects
- FR20: System executes operations in topological order based on the dependency graph
- FR21: System skips resources where desired state already matches actual state (idempotent)
- FR22: System detects circular dependencies and reports the cycle path
- FR23: User can configure output extraction rules to capture fields (IDs, keys) from API responses
- FR24: System resolves parameterized references to actual values at execution time using extracted outputs
- FR25: System reports clear errors when a referenced resource or output field cannot be resolved
- FR26: User can run `restium reconcile --spec <path>` to converge API state to match the spec
- FR27: User can run `restium validate --spec <path>` to check spec validity without making API calls
- FR28: User can enable structured JSON log output via `--json` flag
- FR29: User can run in sidecar mode via `--sidecar` flag to keep the process alive after completion
- FR30: User can configure all flags via `RESTIUM_*` environment variables
- FR31: System provides actionable error messages that include: resource name, HTTP method, endpoint, status code, and a hint at the cause
- FR32: System logs all operations (create, update, delete, skip) with resource identifiers in structured JSON format
- FR33: System exits with meaningful exit codes to signal success or failure to K8s Job controllers
- FR34: System never logs or echoes secret values (tokens, passwords, API keys)
- FR35: System ships as a static binary with no runtime dependencies
- FR36: System is distributed as a distroless/scratch Docker image for linux/amd64 and linux/arm64
- FR37: System is published to crates.io for installation via `cargo install`
- FR38: System is published to GHCR as a container image

### NonFunctional Requirements

- NFR1: Container image has zero CVEs — no OS packages, no shell, no package manager
- NFR2: Secrets (tokens, passwords, API keys) never appear in log output under any verbosity level
- NFR3: All security-sensitive features require explicit opt-in via flags or configuration
- NFR4: All PRs must pass: unit tests, e2e tests, `cargo fmt` check, `cargo clippy` lints — merge is blocked on failure
- NFR5: Release process is fully automated — tagging a version triggers build, container image push to GHCR, and crates.io publish
- NFR6: CI pipeline runs on every PR and every push to main
- NFR7: Cross-platform container images (linux/amd64, linux/arm64) built automatically on release
- NFR8: Documentation has clearly defined audience segments: platform engineers, SecOps, contributors
- NFR9: README enables time-to-first-use under 5 minutes with a copy-paste real-world example
- NFR10: All spec file options are documented with examples and failure modes
- NFR11: Documentation is visually appealing — clear structure, code examples, and diagrams where they add value
- NFR12: Reconciliation is deterministic — same spec + same API state always produces same operations
- NFR13: Operations are idempotent — running reconciliation twice with unchanged spec produces no unnecessary API calls
- NFR14: Container image size under 10MB

### Additional Requirements

- Starter template: Use Initium as structural template — same Cargo.toml patterns, build profile, CI/CD pipeline, container strategy. First implementation story.
- Synchronous runtime only (no async) — ureq v2 for HTTP, rustls v0.23 for TLS
- petgraph crate for directed dependency graph and topological sort
- Custom Logger struct ported from Initium's logging.rs with built-in secret redaction and JSON/text modes
- Plain `Result<(), String>` error handling with `.map_err()` context chaining (Initium pattern)
- All tests in `tests/` directory — no inline `#[cfg(test)]` modules
- Directory-style modules (`mod.rs`) for all new modules
- Helm chart for K8s Job deployment (charts/restium/)
- Release profile: opt-level="z", LTO, single codegen unit, stripped, panic=abort
- Cross-compilation via cargo-zigbuild for x86_64-unknown-linux-musl and aarch64-unknown-linux-musl

### UX Design Requirements

- CLI-only interface, no GUI required

### FR Coverage Map

| FR | Epic | Description |
|---|---|---|
| FR1 | Epic 1 | Declarative YAML spec file |
| FR2 | Epic 1 | Resource endpoints, methods, payloads |
| FR3 | Epic 1 | Global settings inheritance |
| FR4 | Epic 3 | Parameterized references (`${resource.output.field}`) |
| FR5 | Epic 1 | Explicit `depends_on` ordering |
| FR6 | Epic 1 | Schema/reference/graph validation on load |
| FR7 | Epic 2 | Bearer token auth |
| FR8 | Epic 2 | Basic auth |
| FR9 | Epic 2 | API key auth |
| FR10 | Epic 2 | Credentials via env vars |
| FR11 | Epic 2 | OIDC client credentials |
| FR12 | Epic 2 | mTLS with client certificates |
| FR13 | Epic 2 | TLS verification default + `--insecure-tls` |
| FR14 | Epic 2 | Custom CA bundle |
| FR15 | Epic 3 | State discovery via GET |
| FR16 | Epic 3 | Diff computation |
| FR17 | Epic 3 | Create missing resources |
| FR18 | Epic 3 | Update changed resources |
| FR19 | Epic 3 | Explicit deletion |
| FR20 | Epic 3 | Topological execution order |
| FR21 | Epic 3 | Idempotent skip |
| FR22 | Epic 3 | Cycle detection |
| FR23 | Epic 3 | Output extraction rules |
| FR24 | Epic 3 | Reference resolution at execution |
| FR25 | Epic 3 | Clear errors on unresolvable refs |
| FR26 | Epic 3 | `reconcile` subcommand |
| FR27 | Epic 1 | `validate` subcommand |
| FR28 | Epic 1 | `--json` structured logging |
| FR29 | Epic 4 | `--sidecar` mode |
| FR30 | Epic 1 | `RESTIUM_*` env var support |
| FR31 | Epic 3 | Actionable error messages |
| FR32 | Epic 3 | Structured operation logging |
| FR33 | Epic 1 | Meaningful exit codes |
| FR34 | Epic 3 | Secret value redaction |
| FR35 | Epic 1 | Static binary |
| FR36 | Epic 4 | Distroless Docker image |
| FR37 | Epic 4 | crates.io publish |
| FR38 | Epic 4 | GHCR publish |

## Epic List

### Epic 1: Declarative Spec & CLI Foundation
Users can write declarative YAML resource specs and validate them offline with `restium validate --spec <path>`. A working binary with structured JSON logging and environment variable configuration.
**FRs covered:** FR1, FR2, FR3, FR5, FR6, FR27, FR28, FR30, FR33, FR35

### Epic 2: Secure API Connectivity
Users can configure authentication (bearer, basic, API key, OIDC, mTLS) and TLS settings to connect to any REST API securely. Credentials come from environment variables, never spec files.
**FRs covered:** FR7, FR8, FR9, FR10, FR11, FR12, FR13, FR14

### Epic 3: Resource Reconciliation
Users can run `restium reconcile --spec <path>` to converge API state to match their spec. Resources are created, updated, or explicitly deleted in dependency order. Outputs from one resource feed into dependent resources. Unchanged resources are skipped. Errors are actionable and secrets never leak.
**FRs covered:** FR4, FR15, FR16, FR17, FR18, FR19, FR20, FR21, FR22, FR23, FR24, FR25, FR26, FR31, FR32, FR34

### Epic 4: Production Deployment & Distribution
Users can deploy Restium as K8s Jobs or sidecars via distroless containers from GHCR, or install via `cargo install` from crates.io. CI/CD automates the full release pipeline.
**FRs covered:** FR29, FR36, FR37, FR38

## Epic 1: Declarative Spec & CLI Foundation

Users can write declarative YAML resource specs and validate them offline with `restium validate --spec <path>`. A working binary with structured JSON logging and environment variable configuration.

### Story 1.1: Project Scaffold & CLI Skeleton

As a platform engineer,
I want a working `restium` binary with `reconcile` and `validate` subcommands,
So that I have a functional CLI entry point with proper flags and exit codes.

**Acceptance Criteria:**

**Given** the Restium binary is built
**When** the user runs `restium --help`
**Then** it displays available subcommands (`reconcile`, `validate`) and global flags (`--json`, `--spec`, `--sidecar`, `--insecure-tls`)

**Given** the user runs `restium reconcile --spec <path>` or `restium validate --spec <path>`
**When** the spec file does not exist
**Then** the process exits with code 2 and an error message indicating the file was not found

**Given** any global flag (e.g. `--json`)
**When** the equivalent `RESTIUM_*` environment variable is set (e.g. `RESTIUM_JSON=true`)
**Then** the flag value is picked up from the environment variable

**Given** the project scaffold
**When** built with `cargo build --release`
**Then** it produces a statically-linkable binary following the Initium Cargo.toml patterns (opt-level="z", LTO, panic=abort)

**Covers:** FR28, FR30, FR33, FR35, Additional (Initium template, clap CLI)

### Story 1.2: Structured Logging with Secret Redaction

As a platform engineer,
I want structured JSON logging with automatic secret redaction,
So that I can safely aggregate logs in K8s without leaking credentials.

**Acceptance Criteria:**

**Given** the `--json` flag is set
**When** any log message is emitted
**Then** it is written to stderr as a structured JSON object with level, message, and key-value pairs

**Given** the `--json` flag is not set
**When** any log message is emitted
**Then** it is written to stderr in human-readable text format

**Given** a log message that includes a key-value pair where the key matches a sensitive pattern (e.g., `authorization`, `token`, `password`, `api_key`, `client_secret`)
**When** the message is rendered
**Then** the value is replaced with `[REDACTED]`

**Given** an error containing a URL with a query parameter that includes a secret
**When** logged
**Then** the secret portion is redacted

**Covers:** FR28, FR34, NFR2

### Story 1.3: YAML Spec Parsing & Global Settings

As a platform engineer,
I want to define REST resources and global settings in a YAML spec file,
So that my infrastructure configuration is declarative and readable.

**Acceptance Criteria:**

**Given** a YAML spec file with a `global` section defining `base_url` and `default_headers`
**When** parsed
**Then** global settings are loaded and available for resource processing

**Given** a YAML spec file with resource definitions containing `name`, `endpoint`, `method`, and `payload`
**When** parsed
**Then** each resource is loaded into typed Rust structs with all fields accessible

**Given** a resource that does not specify `base_url` or headers
**When** processed
**Then** it inherits the global settings

**Given** a resource that specifies its own `base_url` or headers
**When** processed
**Then** the per-resource values override the global settings

**Given** a YAML spec file with `depends_on` fields on resources
**When** parsed
**Then** the explicit dependency relationships are captured in the resource definitions

**Given** a YAML spec file with a structured payload containing nested objects and arrays
**When** parsed and serialized to JSON
**Then** the structure is preserved faithfully

**Given** a YAML file with syntax errors or unknown fields
**When** parsed
**Then** a clear error message with context (line number or field name) is returned and the process exits with code 2

**Covers:** FR1, FR2, FR3, FR5, FR6 (partially)

### Story 1.4: Spec Validation & Validate Command

As a platform engineer,
I want to run `restium validate --spec <path>` to check my spec file without making API calls,
So that I can catch errors in CI or locally before deploying.

**Acceptance Criteria:**

**Given** a valid spec file with correct schema, valid references, and no circular dependencies
**When** the user runs `restium validate --spec <path>`
**Then** the process exits with code 0 and logs a success message

**Given** a spec file with a reference `${resource_b.output.id}` where `resource_b` does not exist
**When** validated
**Then** the error message identifies the broken reference and the resource containing it, and exits with code 2

**Given** a spec file where resources form a circular dependency (A → B → C → A)
**When** validated
**Then** the error message lists the cycle path and exits with code 2

**Given** a spec file with multiple validation errors (broken references and invalid fields)
**When** validated
**Then** all errors are reported (not just the first one)

**Given** the `--json` flag is set
**When** validation errors are reported
**Then** errors are output in structured JSON format

**Covers:** FR6, FR27

## Epic 2: Secure API Connectivity

Users can configure authentication (bearer, basic, API key, OIDC, mTLS) and TLS settings to connect to any REST API securely. Credentials come from environment variables, never spec files.

### Story 2.1: HTTP Client & TLS Configuration

As a platform engineer,
I want Restium to make HTTPS requests with TLS verification by default and support custom CA bundles,
So that I can connect securely to APIs with internal or self-signed certificates.

**Acceptance Criteria:**

**Given** no TLS flags are set
**When** Restium makes an HTTPS request
**Then** TLS certificates are verified against the system CA bundle

**Given** the `--insecure-tls` flag is set
**When** Restium makes an HTTPS request
**Then** TLS certificate verification is skipped

**Given** a custom CA bundle path is configured in the spec file
**When** Restium makes an HTTPS request
**Then** the custom CA bundle is used for certificate verification

**Given** a custom CA bundle path that does not exist
**When** Restium attempts to load it
**Then** an actionable error message is returned and the process exits with code 2

**Given** the HTTP client wrapper
**When** an `AuthProvider` is configured for the request
**Then** the provider's `apply()` method is called to attach credentials before sending

**Covers:** FR13, FR14, NFR3

### Story 2.2: Bearer Token & Basic Auth Providers

As a platform engineer,
I want to configure bearer token or basic auth for API endpoints via environment variables,
So that I can authenticate against protected APIs without putting credentials in spec files.

**Acceptance Criteria:**

**Given** a resource or global auth config specifying `type: bearer` with `token_env: NETBIRD_TOKEN`
**When** a request is made
**Then** the `Authorization: Bearer <value>` header is set using the value from the `NETBIRD_TOKEN` environment variable

**Given** a resource or global auth config specifying `type: basic` with `username_env` and `password_env`
**When** a request is made
**Then** the `Authorization: Basic <base64>` header is set using credentials from the specified environment variables

**Given** an auth config referencing an environment variable that is not set
**When** the auth provider is initialized
**Then** an actionable error message identifies the missing variable and the process exits with code 2

**Given** any auth credential value
**When** logged (via error messages or debug output)
**Then** the value is redacted by the Logger

**Covers:** FR7, FR8, FR10

### Story 2.3: API Key Authentication

As a platform engineer,
I want to configure API key authentication sent as a header or query parameter,
So that I can connect to APIs that use API key schemes.

**Acceptance Criteria:**

**Given** an auth config specifying `type: api_key` with `header_name` and `key_env`
**When** a request is made
**Then** the specified header is set with the key value from the environment variable

**Given** an auth config specifying `type: api_key` with `query_param` and `key_env`
**When** a request is made
**Then** the key is appended as a query parameter

**Given** an API key value
**When** it appears in any log output
**Then** it is redacted

**Covers:** FR9, FR10

### Story 2.4: OIDC Client Credentials Authentication

As a platform engineer,
I want to configure OIDC/OAuth2 client credentials authentication,
So that I can connect to APIs protected by OAuth2 token endpoints.

**Acceptance Criteria:**

**Given** an auth config specifying `type: oidc` with `token_url`, `client_id_env`, and `client_secret_env`
**When** a request is made
**Then** Restium performs a POST to the token endpoint with `grant_type=client_credentials`, extracts the `access_token` from the JSON response, and sets `Authorization: Bearer <access_token>`

**Given** the token endpoint returns an error (e.g., 401 invalid credentials)
**When** the token request fails
**Then** an actionable error message includes the token URL and status code

**Given** the client secret environment variable
**When** the token request is logged
**Then** the client secret is redacted in all log output

**Given** a valid OIDC config with optional `scope` field
**When** scope is specified
**Then** it is included in the token request body

**Covers:** FR11, FR10

### Story 2.5: mTLS Client Certificate Authentication

As a platform engineer,
I want to configure mutual TLS with client certificates,
So that I can connect to APIs that require certificate-based authentication.

**Acceptance Criteria:**

**Given** an auth config specifying `type: mtls` with `client_cert_path` and `client_key_path`
**When** a TLS connection is established
**Then** the client certificate and key are presented to the server during the TLS handshake

**Given** a client certificate or key file that does not exist or is malformed
**When** Restium attempts to load it
**Then** an actionable error message identifies the problematic file and the process exits with code 2

**Given** mTLS combined with a custom CA bundle
**When** a connection is established
**Then** both the client certificate and the custom CA are used

**Covers:** FR12

## Epic 3: Resource Reconciliation

Users can run `restium reconcile --spec <path>` to converge API state to match their spec. Resources are created, updated, or explicitly deleted in dependency order. Outputs from one resource feed into dependent resources. Unchanged resources are skipped. Errors are actionable and secrets never leak.

### Story 3.1: Dependency Graph & Topological Sort

As a platform engineer,
I want resources to be processed in dependency order with cycle detection,
So that dependent resources always have their prerequisites satisfied before execution.

**Acceptance Criteria:**

**Given** a spec with resources A, B, C where B `depends_on: [A]` and C `depends_on: [B]`
**When** the dependency graph is built and sorted
**Then** the execution order is A → B → C

**Given** a spec with implicit dependencies via references (e.g., resource A's payload contains `${resource_b.output.id}`)
**When** the dependency graph is built
**Then** A depends on B and B is processed before A

**Given** a spec where resources form a cycle (A → B → C → A)
**When** the graph is sorted
**Then** an error message lists the cycle path and the process exits with code 2

**Given** a spec with both explicit `depends_on` and implicit reference dependencies
**When** the graph is built
**Then** both dependency types are merged into a single DAG

**Given** a spec with independent resources (no dependencies between them)
**When** the graph is sorted
**Then** a valid topological order is produced (any order is acceptable)

**Covers:** FR5, FR20, FR22

### Story 3.2: State Discovery & Diff Computation

As a platform engineer,
I want Restium to discover the current API state and compute what needs to change,
So that only necessary operations are performed.

**Acceptance Criteria:**

**Given** a resource with a configured read endpoint (GET URL)
**When** reconciliation starts for that resource
**Then** the current state is fetched via GET and stored for comparison

**Given** a resource where the GET returns 404
**When** the state is discovered
**Then** the resource is marked as not existing (needs creation)

**Given** a desired state that matches the actual state (key-order-independent JSON comparison)
**When** the diff is computed
**Then** the resource is marked as "skip" and no mutation is performed

**Given** a desired state that differs from the actual state
**When** the diff is computed
**Then** the resource is marked as "update"

**Given** JSON objects with keys in different order but same values
**When** compared
**Then** they are considered equal

**Given** JSON arrays with the same elements in different order
**When** compared
**Then** they are considered different (array order is significant)

**Covers:** FR15, FR16, FR21, NFR12, NFR13

### Story 3.3: Resource Create & Update Operations

As a platform engineer,
I want Restium to create missing resources and update changed ones,
So that the API state converges to my declared spec.

**Acceptance Criteria:**

**Given** a resource marked as "create" (does not exist in API)
**When** the operation is executed
**Then** a POST (or configured method) is sent with the resource payload as JSON and the response is logged with resource name, method, endpoint, and status code

**Given** a resource marked as "update" (exists but differs)
**When** the operation is executed
**Then** a PUT (or configured method) is sent with the updated payload

**Given** a resource marked as "skip" (already matches)
**When** the operation is executed
**Then** no HTTP request is made and the skip is logged

**Given** a create or update operation that returns an error (e.g., 403, 500)
**When** the error occurs
**Then** the error message includes: resource name, HTTP method, endpoint, status code, and an actionable hint

**Given** an error response body that may contain secrets
**When** the error is logged
**Then** raw response bodies are not included in the error message

**Covers:** FR17, FR18, FR21, FR31, FR32

### Story 3.4: Output Extraction & Reference Resolution

As a platform engineer,
I want to extract fields from API responses and use them in dependent resource payloads,
So that dynamically assigned IDs flow automatically between resources.

**Acceptance Criteria:**

**Given** a resource with output extraction rules (e.g., `outputs: { id: "id", key: "api_key" }`)
**When** the resource is created or its state is read
**Then** the specified fields are extracted from the JSON response and stored as outputs

**Given** a resource B that was processed and produced output `id: "abc123"`
**When** resource A's payload contains `${resource_b.output.id}`
**Then** the reference is resolved to `"abc123"` in the actual request payload

**Given** a reference `${resource_b.output.id}` where resource B has not been processed yet
**When** reference resolution is attempted
**Then** an error message identifies the unresolved reference (this should not happen due to topological ordering, but is a safety check)

**Given** a reference `${resource_b.output.missing_field}` where the field was not extracted
**When** reference resolution is attempted
**Then** an actionable error identifies the missing output field and the resource it belongs to

**Given** a payload with multiple references to different resources
**When** resolved
**Then** all references are substituted with their actual values

**Covers:** FR4, FR23, FR24, FR25

### Story 3.5: Explicit Resource Deletion

As a platform engineer,
I want to mark resources for explicit deletion in my spec,
So that I can clean up previously created objects as part of reconciliation.

**Acceptance Criteria:**

**Given** a resource in the spec marked for deletion (e.g., `action: delete`)
**When** reconciliation processes that resource
**Then** a DELETE request is sent to the configured endpoint

**Given** a resource marked for deletion that does not exist in the API (GET returns 404)
**When** reconciliation processes it
**Then** the delete is skipped and logged as "already absent"

**Given** multiple resources marked for deletion with dependencies between them
**When** reconciliation processes them
**Then** dependent resources are deleted before their dependencies (reverse topological order for deletes)

**Given** a delete operation that returns an error
**When** the error occurs
**Then** the error message follows the standard format: resource name, HTTP method, endpoint, status code, and hint

**Covers:** FR19

### Story 3.6: Reconcile Command Orchestration

As a platform engineer,
I want to run `restium reconcile --spec <path>` to converge all resources in one command,
So that my infrastructure bootstrapping is a single declarative operation.

**Acceptance Criteria:**

**Given** a valid spec file with multiple resources
**When** `restium reconcile --spec <path>` is executed
**Then** the system: parses the spec, builds the dependency graph, sorts topologically, and for each resource in order: discovers state → computes diff → executes action → extracts outputs

**Given** all resources reconcile successfully
**When** the process completes
**Then** it exits with code 0 and logs a summary of actions taken (created: N, updated: N, deleted: N, skipped: N)

**Given** one or more resources fail during reconciliation
**When** the process completes
**Then** it exits with code 1 and logs which resources failed with actionable errors

**Given** the `--json` flag is set
**When** reconciliation runs
**Then** all operation logs (create, update, delete, skip) are output as structured JSON with consistent key-value pairs (resource, action, method, endpoint, status)

**Given** any authentication credential in the reconciliation flow
**When** it passes through logging
**Then** it is redacted by the Logger

**Covers:** FR26, FR32, FR33, FR34

## Epic 4: Production Deployment & Distribution

Users can deploy Restium as K8s Jobs or sidecars via distroless containers from GHCR, or install via `cargo install` from crates.io. CI/CD automates the full release pipeline.

### Story 4.1: Sidecar Mode

As a platform engineer,
I want to run Restium with `--sidecar` to keep the process alive after reconciliation,
So that I can deploy it as a K8s sidecar container for continuous reconciliation use cases.

**Acceptance Criteria:**

**Given** the `--sidecar` flag is set
**When** reconciliation completes successfully
**Then** the process stays alive (blocks indefinitely) instead of exiting

**Given** the `--sidecar` flag is set
**When** reconciliation fails
**Then** the process stays alive (blocks indefinitely) — it does not exit with an error code

**Given** the `--sidecar` flag is not set
**When** reconciliation completes
**Then** the process exits normally with the appropriate exit code (0 or 1)

**Given** the `RESTIUM_SIDECAR=true` environment variable is set
**When** the binary starts
**Then** sidecar mode is enabled (same as `--sidecar` flag)

**Covers:** FR29

### Story 4.2: Distroless Docker Image & Cross-Compilation

As a platform engineer,
I want a tiny, zero-CVE Docker image for linux/amd64 and linux/arm64,
So that I can deploy Restium in security-hardened K8s environments.

**Acceptance Criteria:**

**Given** the Dockerfile
**When** built
**Then** it uses a multi-stage build with `FROM scratch` for the production image containing only the static binary

**Given** the production image
**When** scanned for vulnerabilities
**Then** zero CVEs are reported (no OS packages, no shell, no package manager)

**Given** the release build
**When** cross-compiled via cargo-zigbuild
**Then** static binaries are produced for both `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`

**Given** the production Docker image
**When** its size is measured
**Then** it is under 10MB

**Covers:** FR35, FR36, NFR1, NFR7, NFR14

### Story 4.3: CI/CD Pipeline

As a developer,
I want automated CI on every PR and automated releases on version tags,
So that code quality is enforced and releases are frictionless.

**Acceptance Criteria:**

**Given** a PR is opened or updated
**When** CI runs
**Then** `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` all pass before merge is allowed

**Given** CI includes e2e tests
**When** the e2e test suite runs
**Then** tests execute against a mock HTTP server and pass

**Given** a version tag is pushed (e.g., `v0.1.0`)
**When** the release pipeline runs
**Then** it cross-compiles for both musl targets, builds multi-arch Docker images, pushes to GHCR, and publishes to crates.io

**Given** CI runs on every push to main
**When** main is updated
**Then** the same checks (fmt, clippy, test) run as on PR

**Covers:** FR37, FR38, NFR4, NFR5, NFR6, NFR7

### Story 4.4: Documentation & Examples

As a platform engineer,
I want a README with a real-world example and spec reference documentation,
So that I can go from zero to a working reconciliation in under 5 minutes.

**Acceptance Criteria:**

**Given** the README
**When** a new user reads it
**Then** it includes: value proposition, quick start with copy-paste commands, a real-world Netbird bootstrapping example, security posture summary, and links to detailed docs

**Given** the examples directory
**When** a user browses it
**Then** it contains at least: `simple.yaml` (minimal getting-started), `netbird.yaml` (real-world Netbird bootstrapping)

**Given** the spec reference documentation
**When** a user looks up a spec option
**Then** every field is documented with description, type, default, example, and failure modes

**Given** a Helm chart in `charts/restium/`
**When** a user deploys via Helm
**Then** it creates a K8s Job with the Restium image and a ConfigMap-mounted spec file

**Covers:** NFR8, NFR9, NFR10, NFR11
