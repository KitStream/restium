# Story 3.6: Reconcile Command Orchestration

Status: done

## Story

As a platform engineer,
I want to run `restium reconcile --spec <path>` to converge all resources in one command,
so that my infrastructure bootstrapping is a single declarative operation.

## Acceptance Criteria

1. **Given** a valid spec file with multiple resources, **When** `restium reconcile --spec <path>` is executed, **Then** the system: parses the spec, builds the dependency graph, sorts topologically, and for each resource in order: discovers state → computes diff → executes action → extracts outputs.

2. **Given** all resources reconcile successfully, **When** the process completes, **Then** it exits with code 0 and logs a summary of actions taken (created: N, updated: N, deleted: N, skipped: N).

3. **Given** one or more resources fail during reconciliation, **When** the process completes, **Then** it exits with code 1 and logs which resources failed with actionable errors.

4. **Given** the `--json` flag is set, **When** reconciliation runs, **Then** all operation logs are output as structured JSON with consistent key-value pairs.

5. **Given** any authentication credential in the reconciliation flow, **When** it passes through logging, **Then** it is redacted by the Logger.

**Covers:** FR26, FR32, FR33, FR34

## Tasks / Subtasks

- [x] Task 1: Implement reconcile orchestrator function (AC: #1, #2, #3)
  - [ ] Function signature: `reconcile(spec: &SpecFile, client: &HttpClient, auth: Option<&dyn AuthProvider>, logger: &Logger) -> Result<(), String>`
  - [ ] Build dependency graph and topological sort
  - [ ] Separate delete resources from non-delete, process non-delete in topo order, delete in reverse topo order
  - [ ] For each resource: resolve references in endpoint/payload → discover state → compute action → execute → extract outputs
  - [ ] Track counts: created, updated, deleted, skipped, failed
  - [ ] Log summary at end
  - [ ] Return Ok on all success, Err on any failure

- [x] Task 2: Wire reconcile command in main.rs (AC: #1, #4)
  - [ ] Replace the placeholder reconcile handler with actual orchestration
  - [ ] Create auth provider from spec
  - [ ] Create HTTP client with TLS config
  - [ ] Call reconcile orchestrator
  - [ ] Exit with code 0 on success, code 1 on failure

- [x] Task 3: Write e2e reconcile tests (AC: #1-#5)
  - [ ] Test reconcile with valid spec against mock server (create + skip)
  - [ ] Test reconcile logs summary
  - [ ] Test reconcile exit code 0 on success
  - [ ] Test reconcile exit code 1 on failure

- [x] Task 4: Update CHANGELOG.md

## Dev Notes

### Architecture

- Orchestrator goes in `src/reconcile/mod.rs` as the top-level `reconcile()` function
- Uses all modules: graph (topo sort), state (discover), diff (compare), execute (act), reference (resolve)
- Resource processing order per architecture: parse → graph → sort → for each: discover → diff → execute → extract
- Exit codes: 0=success, 1=failure, 2=validation (already handled)

### Current main.rs reconcile handler

Currently just logs "Reconciliation complete" after validation. Replace with actual orchestration.

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Process Patterns]
- [Source: _bmad-output/planning-artifacts/epics.md#Story 3.6]

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Completion Notes List

- Implemented full reconcile orchestrator in reconcile/mod.rs
- Orchestration: build graph → topo sort → partition delete/non-delete → process in order → log summary
- Non-delete resources: resolve refs → discover state → compute action → execute → extract outputs
- Delete resources: process in reverse topological order via DELETE
- Wired main.rs reconcile command: creates auth provider, HTTP client, calls orchestrator
- Exit code 0 on success, 1 on failure (was 2 for validation errors, unchanged)
- For skipped resources, outputs extracted from actual state (for dependent resources)
- All 162 tests pass, clippy clean, fmt clean

### File List

- `src/reconcile/mod.rs` (modified — added reconcile() orchestrator, process_resource, process_delete_resource, Summary struct)
- `src/main.rs` (modified — wired reconcile command with auth provider and orchestrator)
- `CHANGELOG.md` (modified — added reconcile orchestration entries)
