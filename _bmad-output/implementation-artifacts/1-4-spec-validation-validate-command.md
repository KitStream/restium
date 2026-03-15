# Story 1.4: Spec Validation & Validate Command

Status: done

## Story

As a platform engineer,
I want to run `restium validate --spec <path>` to check my spec file without making API calls,
so that I can catch errors in CI or locally before deploying.

## Acceptance Criteria

1. **Given** a valid spec file with correct schema, valid references, and no circular dependencies, **When** the user runs `restium validate --spec <path>`, **Then** the process exits with code 0 and logs a success message.

2. **Given** a spec file with a reference `${resource_b.output.id}` where `resource_b` does not exist, **When** validated, **Then** the error message identifies the broken reference and the resource containing it, and exits with code 2.

3. **Given** a spec file where resources form a circular dependency (A -> B -> C -> A), **When** validated, **Then** the error message lists the cycle path and exits with code 2.

4. **Given** a spec file with multiple validation errors (broken references and invalid fields), **When** validated, **Then** all errors are reported (not just the first one).

5. **Given** the `--json` flag is set, **When** validation errors are reported, **Then** errors are output in structured JSON format.

**Covers:** FR6, FR27

## Tasks / Subtasks

- [x] Task 1: Create `src/config/validation.rs` (AC: #2, #3, #4)
  - [x] Added `mod validation;` to config/mod.rs, re-exported `validate_spec`
  - [x] `validate_spec(spec: &SpecFile) -> Vec<String>` collects ALL errors

- [x] Task 2: Implement duplicate resource name detection (AC: #4)
  - [x] HashSet-based detection, error: `"Duplicate resource name: '{name}'"`

- [x] Task 3: Implement reference validation (AC: #2, #4)
  - [x] Recursive `serde_json::Value` scanning for `${resource.output.field}` patterns
  - [x] No regex crate — simple string parsing with `${` / `}` / `.output.` splits
  - [x] Also scans `read_endpoint` for references

- [x] Task 4: Implement `depends_on` validation (AC: #2)
  - [x] Verifies all deps exist in resource list

- [x] Task 5: Implement circular dependency detection (AC: #3)
  - [x] DFS-based cycle detection with Unvisited/InStack/Done states
  - [x] Combines explicit `depends_on` + implicit `${ref}` dependencies
  - [x] Reports cycle path: `"Circular dependency detected: a -> b -> a"`

- [x] Task 6: Integrate validation into validate command (AC: #1, #4, #5)
  - [x] Validates after loading spec, logs each error, exits code 2 on failure
  - [x] JSON mode works via Logger automatically

- [x] Task 7: Write validation unit tests (AC: #1, #2, #3, #4)
  - [x] 14 tests in `tests/validation_test.rs`

- [x] Task 8: Write e2e CLI tests (AC: #1, #2, #3, #5)
  - [x] 3 new e2e tests: broken ref, circular dep, JSON mode errors

- [x] Task 9: Update CHANGELOG.md
  - [x] Added validation entries

- [x] Task 10: Validate full pipeline
  - [x] All 73 tests pass (17 e2e + 24 config + 18 logging + 14 validation)
  - [x] Zero clippy warnings, cargo fmt clean, release builds

## Dev Notes

### Architecture Compliance

- **Module:** `src/config/validation.rs` — sits inside the `config` module per architecture
- **No external graph crate yet:** Story 1.4 does NOT add `petgraph`. Use simple DFS cycle detection. `petgraph` is added in Story 3.1 (Dependency Graph & Topological Sort) for execution ordering. Validation only needs cycle detection, not topological sort.
- **Error handling:** `validate_spec()` returns `Vec<String>` — collects ALL errors, not Result (multiple errors possible)
- **Logger:** Errors logged via `logger.error()` in main.rs, which respects `--json` mode automatically
- **Anti-patterns:** No `unwrap()` in non-test code. No `println!()`.

### Reference Pattern

References use the syntax `${resource_name.output.field_name}`. The regex to extract resource names:
```rust
// Matches ${resource_name.output.field_name}
let re = regex::Regex::new(r"\$\{([a-zA-Z_][a-zA-Z0-9_]*)\.output\.[a-zA-Z_][a-zA-Z0-9_]*\}").unwrap();
```

**Important:** The `regex` crate is NOT in Cargo.toml. For Story 1.4, use simple string scanning instead of regex to avoid adding a dependency. Scan `serde_json::Value` strings recursively for `${...}` patterns.

Alternative approach without regex:
- Find all occurrences of `${` in payload strings
- Extract text between `${` and the next `}`
- Split on `.output.` to get the resource name
- This is sufficient for validation

### Cycle Detection Algorithm

Simple DFS-based detection without `petgraph`:

```rust
fn detect_cycles(resources: &[ResourceSpec]) -> Vec<String> {
    // Build adjacency list from depends_on + implicit refs
    // Run DFS from each node
    // Track visited and in-stack nodes
    // If we visit a node already in-stack, we have a cycle
}
```

States: `Unvisited`, `InStack` (currently being explored), `Done` (fully explored). A cycle is found when we visit a node that is `InStack`.

### Payload Reference Scanning

Must recursively scan `serde_json::Value` for string values containing `${...}`:

```rust
fn extract_references(value: &serde_json::Value) -> Vec<String> {
    match value {
        Value::String(s) => extract_refs_from_string(s),
        Value::Object(map) => map.values().flat_map(extract_references).collect(),
        Value::Array(arr) => arr.iter().flat_map(extract_references).collect(),
        _ => vec![],
    }
}
```

### Previous Story Intelligence

**Story 1.3:**
- `SpecFile` has `global: GlobalConfig` and `resources: Vec<ResourceSpec>`
- `ResourceSpec` has `name`, `depends_on: Option<Vec<String>>`, `payload: Option<serde_json::Value>>`
- `SpecFile::load()` returns `Result<SpecFile, String>`
- `main.rs` calls `SpecFile::load().map_err(|e| (2u8, e))?` then logs resource count
- 23 config tests in `tests/config_test.rs`

**Story 1.2:**
- Logger has `info()`, `warn()`, `error()` methods taking `&[(&str, &str)]` kvs
- Logger respects `--json` flag for structured output
- Error path in main.rs: `logger.error(&message, &[])` then exit code

### Integration with main.rs

Current validate handler:
```rust
Commands::Validate { spec } => {
    check_spec_exists(&spec)?;
    let spec_file = SpecFile::load(&spec).map_err(|e| (2u8, e))?;
    let count = spec_file.resources.len();
    logger.info("Validation passed", &[("resources", &count.to_string())]);
    Ok(())
}
```

After this story:
```rust
Commands::Validate { spec } => {
    check_spec_exists(&spec)?;
    let spec_file = SpecFile::load(&spec).map_err(|e| (2u8, e))?;
    let errors = restium::config::validate_spec(&spec_file);
    if !errors.is_empty() {
        for err in &errors {
            logger.error(err, &[]);
        }
        return Err((2, format!("{} validation error(s) found", errors.len())));
    }
    let count = spec_file.resources.len();
    logger.info("Validation passed", &[("resources", &count.to_string())]);
    Ok(())
}
```

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Structure Patterns] — config/validation.rs module
- [Source: _bmad-output/planning-artifacts/architecture.md#Naming Patterns] — `${resource_name.output.field_name}` syntax
- [Source: _bmad-output/planning-artifacts/architecture.md#Error Message Patterns] — actionable error format
- [Source: _bmad-output/planning-artifacts/epics.md#Story 1.4] — Acceptance criteria, FR coverage
- [Source: _bmad-output/planning-artifacts/prd.md#Configuration & Parsing] — FR6 (validates schema, references, graph)

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Created `src/config/validation.rs` with 4 validation checks: duplicates, depends_on, references, cycles
- Reference scanning uses simple string parsing (`${` / `}` / `.output.` split) — no regex crate added
- Cycle detection via DFS with Unvisited/InStack/Done state machine
- Adjacency list built from both explicit `depends_on` and implicit `${ref}` payload references
- Used owned `HashMap<String, Vec<String>>` for adjacency to avoid lifetime issues with reference scanning
- `validate_spec()` returns `Vec<String>` — collects ALL errors before returning
- main.rs: validate command logs each error individually then returns summary error count
- 14 validation unit tests + 3 e2e CLI tests = 17 new tests (73 total)
- All pipeline checks pass
- Code review fixes: added validate_spec() to reconcile command, added reconcile_broken_spec_exits_2 e2e test

### File List

- `src/config/validation.rs` (new — validate_spec, duplicate/reference/depends_on/cycle checks)
- `src/config/mod.rs` (modified — added `mod validation;` and `pub use validate_spec`)
- `src/main.rs` (modified — integrated validate_spec into validate command)
- `tests/validation_test.rs` (new — 14 validation unit tests)
- `tests/e2e/cli_test.rs` (modified — 4 new e2e tests for validation including reconcile validation)
- `CHANGELOG.md` (modified — added validation entries)
