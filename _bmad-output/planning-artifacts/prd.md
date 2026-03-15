---
stepsCompleted:
  - step-01-init
  - step-02-discovery
  - step-02b-vision
  - step-02c-executive-summary
  - step-03-success
  - step-04-journeys
  - step-05-domain
  - step-06-innovation
  - step-07-project-type
  - step-08-scoping
  - step-09-functional
  - step-10-nonfunctional
  - step-11-polish
inputDocuments:
  - _bmad-output/planning-artifacts/epics.md
documentCounts:
  briefs: 0
  research: 0
  projectDocs: 0
  planningArtifacts: 1
classification:
  projectType: cli_tool
  domain: general
  complexity: low-medium
  projectContext: greenfield
workflowType: 'prd'
---

# Product Requirements Document - Restium

**Author:** Mikkel Damsgaard
**Date:** 2026-03-14

## Executive Summary

Restium is a declarative REST resource reconciler written in Rust. It fills a recurring gap in infrastructure automation: REST APIs that lack a dedicated Kubernetes operator or IaC provider. Users declare desired REST resources in YAML, and Restium converges the actual API state to match — creating, updating, or cleaning up resources as needed.

The primary deployment model is as a Kubernetes Job or sidecar container, running unattended during infrastructure bootstrapping. Target users are platform engineers and cloud infrastructure developers who need to provision resources (e.g., Keycloak realms, API gateway routes, Netbird networks) against REST APIs as part of automated deployment pipelines.

### What Makes This Special

- **Readable over writable.** YAML declarations that any team member can review, vs. curl-in-bash scripts that are effectively write-only code. Configuration is the documentation.
- **Minimal attack surface.** Ships as a distroless/scratch container — no shell, no package manager, nothing to exploit. Security through absence.
- **Tiny footprint.** Designed to run as a lightweight job alongside actual workloads without resource contention.
- **Solves a universal gap.** The distance between "this API exists" and "this API has an operator" is surprisingly common. Restium is the generic, lightweight bridge that eliminates bespoke curl scripts every time this gap appears.

## Project Classification

- **Type:** CLI tool (runs as K8s Jobs/sidecars, invoked from command line)
- **Domain:** DevOps / Infrastructure tooling
- **Complexity:** Low-medium — straightforward domain, technical depth in reconciliation logic and dependency resolution
- **Context:** Greenfield — no existing codebase

## Success Criteria

### User Success

- Platform engineers replace existing bash/curl bootstrapping scripts with declarative YAML configs readable by any team member without explanation.
- New team members understand infrastructure bootstrapping by reading the YAML — no tribal knowledge required.
- Modifications to bootstrapping configuration are reviewable in PRs with clear, visible blast radius.
- Init jobs run unattended and converge correctly on first execution.

### Business Success

- 1,000 GitHub stars within 3 months of public release.
- Measurable GHCR image downloads indicating real-world adoption beyond the originating team.
- Zero security review findings related to bootstrapping containers in deployments using Restium.

### Measurable Outcomes

- Time-to-first-use under 5 minutes (clone, write YAML, run against a test API).
- Container image size under 10MB.
- Bootstrapping config readability: a new team member can understand what resources are provisioned by reading YAML alone.

## User Journeys

### Journey 1: Platform Engineer — "Marcus" (Primary User, Success Path)

Marcus is a platform engineer at a mid-size company. He's setting up Netbird for the team's infrastructure. There's no K8s operator, and the existing bash script with curl calls is 200 lines of fragile spaghetti that nobody wants to touch. Last time someone modified it, it silently double-created resources because the error handling was wrong.

**Opening Scene:** Marcus finds Restium, reads the README, and within 5 minutes understands the value proposition — replace curl scripts with declarative YAML.

**Rising Action:** He writes a 30-line YAML file declaring the Netbird resources — networks, routes, access policies. He adds it as a Job in his Helm chart, referencing the distroless Restium image from GHCR. Dependencies between resources are expressed as references (`${netbird-network.output.id}`), and Restium resolves the execution order automatically.

**Climax:** He deploys to staging. Restium converges correctly on first run — resources created in dependency order, outputs extracted, references resolved. The 200-line bash script is replaced.

**Resolution:** A week later, he needs to add a new network route. He adds 5 lines of YAML, opens a PR. The change is obvious, reviewable, and safe. He reruns the job — Restium detects the existing resources are already correct and only creates the new route.

### Journey 2: Platform Engineer — "Marcus" (Edge Case, Error Recovery)

**Opening Scene:** Marcus deploys a config update to production. The Netbird API returns 403 on one resource creation because the service account token is missing a required scope.

**Rising Action:** The K8s job fails. Marcus checks the logs.

**Climax:** Restium's error message is clear and actionable: "Failed to create resource 'netbird-route-internal': 403 Forbidden on POST /api/routes — check authentication token permissions." No stack traces, no cryptic codes — just what failed, where, and a hint at why.

**Resolution:** Marcus fixes the token scope in the K8s secret, reruns the job. Restium picks up where it matters — resources that already exist are left alone (idempotent), and the previously failed resource is created successfully.

### Journey 3: Team Member / PR Reviewer — "Sofia"

Sofia is a backend developer on Marcus's team. She doesn't write infrastructure config, but she reviews PRs that affect deployment.

**Opening Scene:** Marcus opens a PR adding a new Netbird access control policy. Sofia sees a diff in `restium.yaml` — 8 lines added under a new resource block.

**Rising Action:** She reads the resource name, the endpoint, the payload fields. It's immediately clear: this creates an access policy granting the monitoring team access to the internal network.

**Climax:** She doesn't need to understand curl flags, jq pipelines, or bash conditionals. The YAML is self-documenting. Compare this to the old world: a 40-line bash diff with `curl -X POST ... | jq '.id'` piped into a variable used 30 lines later — she'd have to trace the logic to understand what it does.

**Resolution:** Sofia approves the PR with confidence because the intent is obvious from the config. She understood a bootstrapping change without asking Marcus to explain it.

### Journey 4: SecOps Engineer — "Kai" (Security Evaluation)

Kai is on the security team. A platform engineer wants to introduce a new container into the deployment pipeline. Kai's job is to evaluate the risk.

**Opening Scene:** Kai pulls the Restium container image and runs a vulnerability scan — zero CVEs because there's nothing in the image except a static binary. No shell, no package manager, no libc.

**Rising Action:** He checks the network profile: outbound HTTPS to the target API, no inbound. He reviews the YAML config — secrets aren't in the YAML, they come from K8s secrets mounted as environment variables. The binary doesn't log or echo secret values.

**Climax:** He compares this to the current approach: a bash image with curl, jq, and a shell. That's a much larger attack surface with known CVE exposure in the base image and a shell that could be exploited if the container is compromised.

**Resolution:** Kai blue-stamps Restium. The security posture actually improved by adopting it. Evaluation took under 30 minutes.

### Journey Requirements Summary

| Capability | Revealed By |
|---|---|
| YAML config parsing with clear schema | Marcus (success path), Sofia |
| HTTP client with auth (bearer, basic, API key, OIDC) | Marcus (success path) |
| Dependency graph with parameterized references | Marcus (success path) |
| Idempotent reconciliation (skip unchanged resources) | Marcus (success path, error recovery) |
| Clear, actionable error messages with context | Marcus (error recovery) |
| Output extraction from API responses | Marcus (success path) |
| Distroless/scratch container image | Kai |
| Secrets via environment variables, never logged | Kai |
| mTLS and custom CA support | Kai |
| Self-documenting YAML readable by non-authors | Sofia |

## CLI Tool Specific Requirements

### Project-Type Overview

Restium is a CLI tool designed for both automated (K8s Job/sidecar) and interactive (developer terminal) use. It follows the same interface conventions as the Initium project — subcommand-based architecture, environment variable configuration, and structured JSON logging.

### Command Structure

```
restium [GLOBAL FLAGS] <subcommand> [SUBCOMMAND FLAGS]
```

**Global Flags (MVP):**
- `--json` — Structured JSON log output (default in automated mode)
- `--sidecar` — Keep process alive after completion (for sidecar deployment)
- All flags configurable via `RESTIUM_*` environment variables

**Subcommands (MVP):**

| Command | Purpose |
|---------|---------|
| `reconcile` | Converge actual API state to match desired state from spec |
| `validate` | Validate spec file (schema, references, dependency graph) without making API calls |

**Subcommands (Future/Interactive Mode):**

| Command | Purpose |
|---------|---------|
| `plan` | Show what changes would be made without executing |
| `apply` | Execute planned changes |
| `destroy` | Tear down all managed resources |

### Technical Architecture Considerations

- **Config input:** `--spec <path>` flag pointing to YAML spec file, consistent with Initium's `--spec` pattern
- **Output:** Structured JSON logs for K8s log aggregation; human-readable output not required for MVP
- **Security:** Explicit opt-in for security-sensitive features (e.g., `--insecure-tls`), consistent with Initium's PSA restricted compatible posture
- **Secrets:** Via environment variables (`RESTIUM_*`) or K8s-mounted secrets, never in spec files

### Implementation Considerations

- Static binary, no runtime dependencies — enables distroless/scratch container
- Shell completion deferred to future interactive mode
- Sidecar mode keeps process alive for continuous reconciliation use cases
- Exit codes must be meaningful for K8s Job success/failure detection

## Project Scoping & Phased Development

### MVP Strategy & Philosophy

**MVP Approach:** Problem-solving MVP — the smallest tool that solves a real, recurring pain (replacing bash/curl bootstrapping scripts with declarative YAML).

**Resource Requirements:** Team project, Rust expertise required. Single crate, no external service dependencies.

### MVP Feature Set (Phase 1)

**Core User Journeys Supported:**
- Marcus: full success path (write YAML, deploy as Job, converge resources)
- Marcus: error recovery (clear errors, idempotent rerun)
- Sofia: PR review (readable YAML diffs)
- Kai: security evaluation (distroless image, no secrets in config)

**Must-Have Capabilities:**
- YAML spec parsing with schema validation (`--spec <path>`)
- HTTP client with JSON payloads
- Authentication: bearer token, basic auth, API key, OIDC client credentials (via env vars)
- mTLS with client certificates, custom CA bundles, TLS verification by default
- Dependency graph with parameterized references (`${resource.output.field}`)
- Reconciliation: create, update, and explicit delete to converge to desired state
- Output extraction from API responses for cross-resource references
- Cycle detection in dependency graph
- `reconcile` and `validate` subcommands
- `--json` structured logging, `--sidecar` mode
- `RESTIUM_*` environment variable support for all flags
- Distroless/scratch Docker image (linux/amd64, linux/arm64)
- CI pipeline (clippy, fmt, tests, e2e tests)
- Publish to crates.io and GHCR
- README with compelling example (Netbird bootstrapping use case)

### Post-MVP Features

**Phase 2 (Growth):**
- Multi-file configuration support
- Retry with configurable backoff for transient failures
- State persistence for drift detection
- Shell completion
- `destroy` subcommand for teardown
- Human-readable output mode for interactive terminal use

**Phase 3 (Expansion — "Terraform for REST"):**
- `plan` / `apply` workflow for interactive use cases
- Plugin system for common REST APIs (Keycloak, Netbird, API gateways)
- Community-contributed plugin registry
- Advanced diffing and drift reporting

### Risk Mitigation Strategy

**Technical Risks:** Reconciliation logic (diffing, idempotency, dependency ordering) is non-trivial but well-understood by the team. No novel technology risks. Mitigation: comprehensive e2e tests against mock APIs.

**Market Risks:** Primary risk is discoverability — the tool solves a real problem but the audience doesn't know it exists. Mitigation: invest in a compelling README with a real-world example (Netbird), shareable demo output, and positioning that makes the value obvious in 30 seconds. Target dev communities where the pain is felt (K8s, platform engineering).

**Resource Risks:** Team project with Rust expertise. No external dependencies or third-party service risks. If resources constrain, Phase 2/3 features defer cleanly without affecting MVP value.

## Functional Requirements

### Configuration & Parsing

- **FR1:** User can define REST resources declaratively in a single YAML spec file
- **FR2:** User can specify resource endpoints, HTTP methods, and structured YAML payloads per resource
- **FR3:** User can define global settings (base URL, default headers) that apply to all resources unless overridden
- **FR4:** User can define parameterized references between resources using `${resource_name.output.field}` syntax
- **FR5:** User can define explicit ordering constraints between resources via `depends_on`
- **FR6:** System validates spec file schema, references, and dependency graph on load and reports all errors with context

### Authentication & TLS

- **FR7:** User can configure bearer token authentication for API endpoints
- **FR8:** User can configure basic auth (username/password) for API endpoints
- **FR9:** User can configure API key authentication for API endpoints
- **FR10:** User can supply authentication credentials via environment variables, never in spec files
- **FR11:** User can configure OIDC/OAuth2 client credentials authentication for API endpoints
- **FR12:** User can configure mutual TLS (mTLS) authentication with client certificates for API endpoints
- **FR13:** System verifies TLS certificates by default and requires explicit `--insecure-tls` opt-in to skip verification
- **FR14:** User can specify a custom CA bundle for connecting to APIs with internal/self-signed certificates

### Reconciliation

- **FR15:** System can discover current state of resources via GET requests to configured read endpoints
- **FR16:** System can compute diff between desired state (spec) and actual state (API) per resource
- **FR17:** System can create resources that exist in spec but not in the API
- **FR18:** System can update resources where desired state differs from actual state
- **FR19:** User can mark specific resources for explicit deletion to clean up previously auto-created objects
- **FR20:** System executes operations in topological order based on the dependency graph
- **FR21:** System skips resources where desired state already matches actual state (idempotent)
- **FR22:** System detects circular dependencies and reports the cycle path

### Output Extraction & References

- **FR23:** User can configure output extraction rules to capture fields (IDs, keys) from API responses
- **FR24:** System resolves parameterized references to actual values at execution time using extracted outputs
- **FR25:** System reports clear errors when a referenced resource or output field cannot be resolved

### CLI Interface

- **FR26:** User can run `restium reconcile --spec <path>` to converge API state to match the spec
- **FR27:** User can run `restium validate --spec <path>` to check spec validity without making API calls
- **FR28:** User can enable structured JSON log output via `--json` flag
- **FR29:** User can run in sidecar mode via `--sidecar` flag to keep the process alive after completion
- **FR30:** User can configure all flags via `RESTIUM_*` environment variables

### Error Handling & Observability

- **FR31:** System provides actionable error messages that include: resource name, HTTP method, endpoint, status code, and a hint at the cause
- **FR32:** System logs all operations (create, update, delete, skip) with resource identifiers in structured JSON format
- **FR33:** System exits with meaningful exit codes to signal success or failure to K8s Job controllers
- **FR34:** System never logs or echoes secret values (tokens, passwords, API keys)

### Packaging & Distribution

- **FR35:** System ships as a static binary with no runtime dependencies
- **FR36:** System is distributed as a distroless/scratch Docker image for linux/amd64 and linux/arm64
- **FR37:** System is published to crates.io for installation via `cargo install`
- **FR38:** System is published to GHCR as a container image

## Non-Functional Requirements

### Security

- **NFR1:** Container image has zero CVEs — no OS packages, no shell, no package manager
- **NFR2:** Secrets (tokens, passwords, API keys) never appear in log output under any verbosity level
- **NFR3:** All security-sensitive features require explicit opt-in via flags or configuration

### CI/CD & Code Quality

- **NFR4:** All PRs must pass: unit tests, e2e tests, `cargo fmt` check, `cargo clippy` lints — merge is blocked on failure
- **NFR5:** Release process is fully automated — tagging a version triggers build, container image push to GHCR, and crates.io publish (following the Initium release model)
- **NFR6:** CI pipeline runs on every PR and every push to main
- **NFR7:** Cross-platform container images (linux/amd64, linux/arm64) built automatically on release

### Documentation

- **NFR8:** Documentation has clearly defined audience segments: platform engineers (getting started, spec reference), SecOps (security posture, container scanning), contributors (architecture, development setup)
- **NFR9:** README enables time-to-first-use under 5 minutes with a copy-paste real-world example
- **NFR10:** All spec file options are documented with examples and failure modes
- **NFR11:** Documentation is visually appealing — not a wall of text, uses clear structure, code examples, and diagrams where they add value

### Reliability

- **NFR12:** Reconciliation is deterministic — same spec + same API state always produces same operations
- **NFR13:** Operations are idempotent — running reconciliation twice with unchanged spec produces no unnecessary API calls
- **NFR14:** Container image size under 10MB
