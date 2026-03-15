# Story 3.4: Output Extraction & Reference Resolution

Status: done

## Story

As a platform engineer,
I want to extract fields from API responses and use them in dependent resource payloads,
so that dynamically assigned IDs flow automatically between resources.

## Acceptance Criteria

1. **Given** a resource with output extraction rules (e.g., `outputs: { id: "id", key: "api_key" }`), **When** the resource is created or its state is read, **Then** the specified fields are extracted from the JSON response and stored as outputs.

2. **Given** a resource B that was processed and produced output `id: "abc123"`, **When** resource A's payload contains `${resource_b.output.id}`, **Then** the reference is resolved to `"abc123"` in the actual request payload.

3. **Given** a reference `${resource_b.output.id}` where resource B has not been processed yet, **When** reference resolution is attempted, **Then** an error message identifies the unresolved reference.

4. **Given** a reference `${resource_b.output.missing_field}` where the field was not extracted, **When** reference resolution is attempted, **Then** an actionable error identifies the missing output field and the resource it belongs to.

5. **Given** a payload with multiple references to different resources, **When** resolved, **Then** all references are substituted with their actual values.

**Covers:** FR4, FR23, FR24, FR25

## Tasks / Subtasks

- [x] Task 1: Create `src/reference/mod.rs` module (AC: #1-#5)
  - [ ] `OutputStore` — HashMap<String, HashMap<String, String>> mapping resource_name → field_name → value
  - [ ] `extract_outputs(resource_name, response_body, output_rules) -> Result<(), String>` — extract fields from response
  - [ ] `resolve_references(payload: &Value, outputs: &OutputStore) -> Result<Value, String>` — substitute all `${resource.output.field}` refs
  - [ ] `resolve_string(s: &str, outputs: &OutputStore) -> Result<String, String>` — resolve refs in a single string

- [x] Task 2: Register reference module in lib.rs

- [x] Task 3: Write tests in `tests/reference_test.rs` (AC: #1-#5)
  - [ ] Extract single output field
  - [ ] Extract multiple output fields
  - [ ] Missing field in response returns error
  - [ ] Resolve single reference in string
  - [ ] Resolve multiple references in payload
  - [ ] Unresolved resource reference returns error
  - [ ] Missing output field reference returns error
  - [ ] Nested payload references resolved recursively
  - [ ] Non-string values pass through unchanged
  - [ ] String without references passes through unchanged

- [x] Task 4: Update CHANGELOG.md

## Dev Notes

### Architecture

- Module: `src/reference/mod.rs` per architecture
- OutputStore is a simple nested HashMap, not a new struct type (keep it simple)
- Reference syntax: `${resource_name.output.field_name}`
- Resolution must handle refs in: endpoint strings, payload values (recursive), read_endpoint strings

### Existing ref extraction

validation.rs has `extract_refs_from_string()` but that returns (resource_name, full_expr) pairs.
For resolution, we need to actually replace the `${...}` patterns with values.

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Structure Patterns] — reference/ module
- [Source: _bmad-output/planning-artifacts/epics.md#Story 3.4]

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Completion Notes List

- Created reference/mod.rs with OutputStore type, extract_outputs, resolve_references, resolve_string
- extract_outputs handles string, number, bool, null, and complex JSON values
- resolve_references walks JSON recursively, resolve_string handles individual strings
- Actionable errors for: unprocessed resource, missing output field
- 14 new reference tests, all pass, clippy clean

### File List

- `src/reference/mod.rs` (new — OutputStore, extract_outputs, resolve_references, resolve_string)
- `src/lib.rs` (modified — added `pub mod reference`)
- `tests/reference_test.rs` (new — 14 tests)
- `CHANGELOG.md` (modified — added reference module entries)
