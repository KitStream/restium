---
stepsCompleted: []
inputDocuments: []
---

# Restium - Epic Breakdown

## Overview

This document provides the complete epic and story breakdown for Restium, a declarative reconciling REST client implemented in Rust. Restium manages CRUD objects against REST APIs using YAML-based declarative configuration, supporting dependency graphs, parameterized references, and configurable output format extraction.

## Requirements Inventory

### Functional Requirements

- FR-1: Declarative YAML configuration for REST resources
- FR-2: CRUD operations (Create, Read, Update, Delete) against REST APIs
- FR-3: Reconciliation engine that converges actual state to desired state
- FR-4: Dependency graph between resources (implicit via references, explicit via depends_on)
- FR-5: Parameterized references allowing resource A to refer to outputs of resource B
- FR-6: Structured YAML payloads for REST request bodies
- FR-7: Configurable output format snippets to extract IDs/primary keys from responses
- FR-8: JSON/YAML payload support only (no XML, form-data, etc.)
- FR-9: Authentication support for REST APIs (bearer token, basic auth, API key)
- FR-10: Ordered execution based on dependency resolution (topological sort)

### NonFunctional Requirements

- NFR-1: Super tiny Docker container (FROM scratch or distroless)
- NFR-2: Cross-platform Docker image builds (linux/amd64, linux/arm64)
- NFR-3: Publish to crates.io
- NFR-4: CI/CD pipeline with lint, test, build, release
- NFR-5: Deterministic reconciliation (same input always produces same plan)
- NFR-6: Clear error messages with context on failures
- NFR-7: Idempotent operations where possible

### Additional Requirements

- None at this stage

### UX Design Requirements

- CLI-only interface, no GUI required

### FR Coverage Map

| Requirement | Epic |
|---|---|
| FR-1 | Epic 1: YAML Configuration & Parsing |
| FR-2 | Epic 2: REST Client Engine |
| FR-3 | Epic 4: Reconciliation Engine |
| FR-4, FR-5 | Epic 3: Dependency Graph & References |
| FR-6 | Epic 1: YAML Configuration & Parsing |
| FR-7 | Epic 2: REST Client Engine |
| FR-8 | Epic 2: REST Client Engine |
| FR-9 | Epic 2: REST Client Engine |
| FR-10 | Epic 3: Dependency Graph & References |
| NFR-1, NFR-2, NFR-3, NFR-4 | Epic 5: Packaging & CI/CD |

## Epic List

1. Epic 1: YAML Configuration & Parsing
2. Epic 2: REST Client Engine
3. Epic 3: Dependency Graph & References
4. Epic 4: Reconciliation Engine
5. Epic 5: CLI & User Experience
6. Epic 6: Packaging, CI/CD & Release

## Epic 1: YAML Configuration & Parsing

Define and implement the declarative YAML configuration schema that describes REST resources, their endpoints, payloads, and relationships.

### Story 1.1: Define YAML Configuration Schema

As a user,
I want a well-defined YAML schema for declaring REST resources,
So that I can declaratively describe the desired state of my REST API objects.

**Acceptance Criteria:**

**Given** a YAML configuration file
**When** it contains resource definitions with name, endpoint, method, and payload
**Then** the parser validates and loads the configuration into typed Rust structs

**Given** a YAML configuration file with syntax errors
**When** it is parsed
**Then** a clear error message with line number and context is returned

### Story 1.2: Structured YAML Payloads

As a user,
I want to specify REST payloads as structured YAML within the configuration,
So that I can define request bodies declaratively without writing raw JSON.

**Acceptance Criteria:**

**Given** a resource with a YAML-structured payload
**When** the resource is processed
**Then** the payload is serialized to JSON for the REST request

**Given** a payload with nested objects and arrays
**When** serialized
**Then** the JSON output preserves the structure faithfully

### Story 1.3: Global Configuration

As a user,
I want to define global settings (base URL, authentication, headers),
So that I don't repeat common configuration across resources.

**Acceptance Criteria:**

**Given** a YAML file with a global section defining base_url and headers
**When** resources are processed
**Then** they inherit global settings unless overridden per-resource

### Story 1.4: Multi-file Configuration

As a user,
I want to split configuration across multiple YAML files,
So that I can organize large configurations by domain or team.

**Acceptance Criteria:**

**Given** a directory of YAML files or a glob pattern
**When** restium loads configuration
**Then** all files are merged into a unified resource set

## Epic 2: REST Client Engine

Implement the HTTP client layer that performs CRUD operations against REST APIs with JSON/YAML payloads.

### Story 2.1: HTTP Client with JSON Payloads

As a user,
I want restium to make HTTP requests with JSON payloads,
So that it can interact with standard REST APIs.

**Acceptance Criteria:**

**Given** a resource with a POST/PUT/PATCH method and payload
**When** the operation is executed
**Then** the payload is sent as application/json with correct HTTP method

**Given** a resource with a GET method
**When** the operation is executed
**Then** the response body is parsed as JSON

### Story 2.2: Authentication Support

As a user,
I want to configure authentication for API endpoints,
So that restium can manage resources on protected APIs.

**Acceptance Criteria:**

**Given** global or per-resource auth configuration (bearer, basic, api-key)
**When** a request is made
**Then** the correct authentication header is included

### Story 2.3: Output Format Extraction

As a user,
I want to configure output snippets that extract IDs and primary keys from API responses,
So that dependent resources can reference them.

**Acceptance Criteria:**

**Given** an output configuration with a JSONPath or field-path expression
**When** a resource is created/read
**Then** the specified fields are extracted and stored as outputs

**Given** an output extraction that fails (field missing)
**When** the operation completes
**Then** a clear error indicates which output field could not be extracted

### Story 2.4: Error Handling & Retries

As a user,
I want sensible error handling and optional retries,
So that transient failures don't break the reconciliation.

**Acceptance Criteria:**

**Given** a request that returns a 5xx error
**When** retries are configured
**Then** the request is retried with backoff up to the configured limit

## Epic 3: Dependency Graph & References

Implement the dependency resolution system that ensures resources are created/updated/deleted in the correct order, with parameterized references between resources.

### Story 3.1: Implicit Dependencies via References

As a user,
I want to use references like `${resource_b.output.id}` in resource A's payload,
So that resource A automatically depends on resource B.

**Acceptance Criteria:**

**Given** a resource A with a reference to resource B's output
**When** the dependency graph is built
**Then** A depends on B and B is processed before A

**Given** a reference to a non-existent resource
**When** the configuration is loaded
**Then** a clear error identifies the broken reference

### Story 3.2: Explicit Dependencies

As a user,
I want to declare explicit `depends_on` relationships,
So that I can express ordering constraints not captured by references.

**Acceptance Criteria:**

**Given** a resource with `depends_on: [resource_c]`
**When** the dependency graph is built
**Then** resource_c is processed before this resource

### Story 3.3: Dependency Graph Validation

As a user,
I want the tool to detect circular dependencies,
So that I get a clear error instead of an infinite loop.

**Acceptance Criteria:**

**Given** resources A -> B -> C -> A (circular)
**When** the graph is validated
**Then** an error lists the cycle path

### Story 3.4: Topological Execution Order

As a user,
I want resources to be processed in topological order,
So that dependencies are always satisfied before dependent resources.

**Acceptance Criteria:**

**Given** a valid DAG of resources
**When** reconciliation runs
**Then** resources are processed in a valid topological order

### Story 3.5: Reference Resolution

As a user,
I want references in payloads to be resolved to actual values at execution time,
So that dynamically assigned IDs can be used in dependent resources.

**Acceptance Criteria:**

**Given** resource B was created and produced output `id: 42`
**When** resource A's payload contains `${resource_b.output.id}`
**Then** the reference is resolved to `42` in the actual request payload

## Epic 4: Reconciliation Engine

Implement the core reconciliation loop that compares desired state to actual state and performs the minimum set of operations to converge.

### Story 4.1: State Discovery (Read Current State)

As a user,
I want restium to discover the current state of resources via GET requests,
So that it can determine what needs to change.

**Acceptance Criteria:**

**Given** a resource with a configured read endpoint
**When** reconciliation starts
**Then** the current state is fetched and stored for comparison

### Story 4.2: Diff Calculation

As a user,
I want restium to compute the diff between desired and actual state,
So that only necessary changes are made.

**Acceptance Criteria:**

**Given** a desired state that matches the actual state
**When** reconciliation runs
**Then** no mutation operations are performed for that resource

**Given** a desired state that differs from actual state
**When** reconciliation runs
**Then** an update operation is planned

### Story 4.3: Plan & Apply Model

As a user,
I want a plan/apply workflow (like terraform),
So that I can review changes before they are executed.

**Acceptance Criteria:**

**Given** a `restium plan` command
**When** executed
**Then** it shows what would be created, updated, or deleted without making changes

**Given** a `restium apply` command
**When** executed
**Then** the planned changes are applied

### Story 4.4: Resource Deletion

As a user,
I want resources removed from configuration to be deleted from the API,
So that the actual state converges to the desired state.

**Acceptance Criteria:**

**Given** a resource that exists in the API but not in configuration
**When** reconciliation runs
**Then** a DELETE operation is planned/executed (with reverse dependency order)

### Story 4.5: State Persistence

As a user,
I want restium to persist known state locally,
So that it can detect drift and deletions efficiently.

**Acceptance Criteria:**

**Given** a successful reconciliation
**When** it completes
**Then** the current state and outputs are persisted to a state file

## Epic 5: CLI & User Experience

Implement the command-line interface and user-facing features.

### Story 5.1: CLI Structure

As a user,
I want a clear CLI with subcommands (plan, apply, validate, destroy),
So that I can easily interact with restium.

**Acceptance Criteria:**

**Given** the `restium` binary
**When** run with `--help`
**Then** it shows available subcommands and global options

### Story 5.2: Validate Command

As a user,
I want a `validate` subcommand,
So that I can check my configuration without making any API calls.

**Acceptance Criteria:**

**Given** `restium validate -f config.yaml`
**When** executed
**Then** it validates schema, references, and dependency graph, reporting all errors

### Story 5.3: Dry-run / Plan Output

As a user,
I want clear, readable plan output showing intended changes,
So that I can review before applying.

**Acceptance Criteria:**

**Given** `restium plan`
**When** changes are needed
**Then** output shows each resource with action (create/update/delete) and a diff of payload changes

### Story 5.4: Destroy Command

As a user,
I want a `destroy` subcommand,
So that I can tear down all managed resources in reverse dependency order.

**Acceptance Criteria:**

**Given** `restium destroy`
**When** confirmed
**Then** all managed resources are deleted in reverse topological order

## Epic 6: Packaging, CI/CD & Release

Set up the build pipeline, Docker packaging, and release automation.

### Story 6.1: CI Pipeline

As a developer,
I want automated CI that runs lint, test, and build on every PR,
So that code quality is maintained.

**Acceptance Criteria:**

**Given** a PR is opened
**When** CI runs
**Then** clippy, fmt check, and tests all pass before merge is allowed

### Story 6.2: Cross-platform Docker Image

As a user,
I want a tiny Docker image for linux/amd64 and linux/arm64,
So that I can run restium in any container environment.

**Acceptance Criteria:**

**Given** a release tag
**When** the release pipeline runs
**Then** a multi-arch Docker image is pushed to GHCR

### Story 6.3: Crates.io Publishing

As a developer,
I want automatic crates.io publishing on release,
So that users can install restium via `cargo install`.

**Acceptance Criteria:**

**Given** a release tag
**When** the release pipeline runs
**Then** the crate is published to crates.io

### Story 6.4: Auto-tagging

As a developer,
I want automatic git tag creation when Cargo.toml version is bumped,
So that the release process is frictionless.

**Acceptance Criteria:**

**Given** a merge to main that changes the version in Cargo.toml
**When** the auto-tag workflow runs
**Then** a git tag matching the version is created and pushed
