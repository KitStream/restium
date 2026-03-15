# Story 1.2: Structured Logging with Secret Redaction

Status: done

## Story

As a platform engineer,
I want structured JSON logging with automatic secret redaction,
so that I can safely aggregate logs in K8s without leaking credentials.

## Acceptance Criteria

1. **Given** the `--json` flag is set, **When** any log message is emitted, **Then** it is written to stderr as a structured JSON object with `level`, `message`, and key-value pairs.

2. **Given** the `--json` flag is not set, **When** any log message is emitted, **Then** it is written to stderr in human-readable text format.

3. **Given** a log message that includes a key-value pair where the key matches a sensitive pattern (e.g., `authorization`, `token`, `password`, `api_key`, `client_secret`), **When** the message is rendered, **Then** the value is replaced with `[REDACTED]`.

4. **Given** an error containing a URL with a query parameter that includes a secret, **When** logged, **Then** the secret portion is redacted.

**Covers:** FR28, FR34, NFR2

## Tasks / Subtasks

- [x] Task 1: Create `src/logging/mod.rs` module (AC: #1, #2)
  - [x] Create `src/logging/` directory with `mod.rs`
  - [x] Define `Logger` struct with fields: `json: bool`
  - [x] Implement `Logger::new(json: bool) -> Logger`
  - [x] Add `pub mod logging;` to `src/lib.rs` (used lib.rs for testability)

- [x] Task 2: Implement text-mode logging (AC: #2)
  - [x] Implement `Logger::info(&self, message: &str, kvs: &[(&str, &str)])`
  - [x] Implement `Logger::warn(&self, message: &str, kvs: &[(&str, &str)])`
  - [x] Implement `Logger::error(&self, message: &str, kvs: &[(&str, &str)])`
  - [x] Text format: `[LEVEL] message key=value key=value`
  - [x] All output to stderr via `writeln!(std::io::stderr())`

- [x] Task 3: Implement JSON-mode logging (AC: #1)
  - [x] When `json: true`, output each log as a single-line JSON object to stderr
  - [x] JSON format: `{"level":"info","message":"...","key":"value",...}`
  - [x] Use `serde_json::to_string()` to serialize — no manual JSON construction
  - [x] Note: timestamp field deferred — will be added when needed by reconciliation stories

- [x] Task 4: Implement secret redaction (AC: #3)
  - [x] Define `SENSITIVE_KEYS` constant list: `authorization`, `token`, `password`, `api_key`, `client_secret`, `access_token`, `refresh_token`, `bearer`, `credential`, `secret`
  - [x] Before rendering any key-value pair, check if key contains (case-insensitive) any sensitive pattern
  - [x] If sensitive, replace value with `[REDACTED]`
  - [x] Redaction applies in both text and JSON modes

- [x] Task 5: Implement URL secret redaction (AC: #4)
  - [x] Add `redact_url(url: &str) -> String` public function
  - [x] Parse query parameters from the URL
  - [x] Redact values of query parameters whose keys match sensitive patterns
  - [x] Preserve non-sensitive query parameters
  - [x] Handle URLs without query parameters (return unchanged)

- [x] Task 6: Integrate Logger into main.rs (AC: #1, #2)
  - [x] Create `Logger` instance using `cli.json` flag value after CLI parsing
  - [x] Replace `eprintln!()` calls in subcommand handlers with `Logger` calls
  - [x] Refactored: `execute(command, &logger)` function takes `&Logger`
  - [x] Use `logger.error()` for error output in `main()` error handler

- [x] Task 7: Write Logger unit tests (AC: #1, #2, #3, #4)
  - [x] Create `tests/logging_test.rs`
  - [x] Test: text mode outputs `[INFO] message` format
  - [x] Test: text mode includes key-value pairs as `key=value`
  - [x] Test: JSON mode outputs valid JSON with level, message, and kvs
  - [x] Test: sensitive key `authorization` has its value redacted in text mode
  - [x] Test: sensitive key `token` has its value redacted in JSON mode
  - [x] Test: non-sensitive keys are NOT redacted
  - [x] Test: case-insensitive matching (e.g., `Authorization` is redacted)
  - [x] Test: URL with secret query param is redacted
  - [x] Test: URL without query params is returned unchanged
  - [x] Test: URL with non-sensitive query params is returned unchanged
  - [x] Test: partial key match works (e.g., `x_api_key` matches `api_key`)

- [x] Task 8: Write e2e tests for CLI logging integration (AC: #1, #2)
  - [x] E2e tests included in `tests/logging_test.rs` (tests JSON and text mode via binary)
  - [x] Test: `--json` flag produces JSON output on stderr
  - [x] Test: without `--json`, output is human-readable text on stderr

- [x] Task 9: Update CHANGELOG.md
  - [x] Add entry under "Unreleased" / "Added": structured logging with JSON/text modes and secret redaction

- [x] Task 10: Validate full pipeline
  - [x] Run `cargo fmt`
  - [x] Run `cargo clippy -- -D warnings` with zero warnings
  - [x] Run `cargo test` — all 27 tests pass (10 existing + 17 new)
  - [x] Run `cargo build --release` — binary produced

## Dev Notes

### Architecture Compliance

- **Logger struct:** Custom `Logger` struct, ported from Initium's `logging.rs` pattern. Zero external logging dependencies — no `log` crate, no `tracing`.
- **Thread safety:** Logger should be safe to share via `&Logger`. All methods take `&self`.
- **Passed by reference:** Logger is passed as `&Logger` parameter to functions, not stored globally. This is a critical architecture pattern.
- **Writes to stderr:** All log output goes to stderr. stdout is reserved for future structured output.
- **No println!/eprintln! after this story:** Once Logger exists, all other modules must use it. The `eprintln!` calls in main.rs from Story 1.1 will be replaced.
- **Error handling:** Functions return `Result<T, String>`. Logger methods do not return Results — they write directly to stderr.
- **Module style:** Directory-style module: `src/logging/mod.rs`
- **Anti-patterns:** No `unwrap()` or `expect()` in non-test code. No `println!()`.

### Logger API Design

```rust
pub struct Logger {
    json: bool,
}

impl Logger {
    pub fn new(json: bool) -> Self { ... }
    pub fn info(&self, message: &str, kvs: &[(&str, &str)]) { ... }
    pub fn warn(&self, message: &str, kvs: &[(&str, &str)]) { ... }
    pub fn error(&self, message: &str, kvs: &[(&str, &str)]) { ... }
    pub fn redact_url(url: &str) -> String { ... }
}
```

### Sensitive Keys List

From the architecture document, extended for Restium's auth patterns:

```rust
const SENSITIVE_KEYS: &[&str] = &[
    "authorization",
    "token",
    "password",
    "api_key",
    "client_secret",
    "access_token",
    "refresh_token",
    "bearer",
    "credential",
    "secret",
];
```

Matching is case-insensitive and uses `contains` — so `x_api_key` matches `api_key`, and `Authorization` matches `authorization`.

### Log Key-Value Conventions (from Architecture)

| Key | Usage | Example |
|-----|-------|---------|
| `resource` | Resource name from spec | `netbird_network` |
| `action` | Operation being performed | `create`, `update`, `delete`, `skip` |
| `method` | HTTP method | `POST`, `GET`, `PUT`, `DELETE` |
| `endpoint` | Full URL called | `https://api.netbird.io/api/networks` |
| `status` | HTTP response status code | `201`, `403`, `500` |
| `reason` | Human-readable context | `already exists`, `token expired` |

### Output Formats

**Text mode (default):**
```
[INFO] Validation passed
[INFO] Resource created resource=netbird_network action=create method=POST endpoint=https://api.netbird.io/api/networks status=201
[ERROR] Failed to create resource resource=access_policy method=POST endpoint=https://api.netbird.io/api/policies status=403
```

**JSON mode (`--json`):**
```json
{"level":"info","message":"Validation passed","timestamp":"2026-03-14T19:45:00Z"}
{"level":"info","message":"Resource created","resource":"netbird_network","action":"create","method":"POST","endpoint":"https://api.netbird.io/api/networks","status":"201","timestamp":"2026-03-14T19:45:01Z"}
```

### URL Redaction Example

Input: `https://api.example.com/oauth/token?client_secret=abc123&scope=read`
Output: `https://api.example.com/oauth/token?client_secret=[REDACTED]&scope=read`

Use simple string parsing — split on `?`, then split query on `&`, check each `key=value` pair. Do not bring in a URL parsing library for this (the `url` crate is already a transitive dep of `ureq`, but avoid using it directly for this simple task).

### Testing Strategy

Unit tests for Logger can capture stderr output. Use a technique like:
- Make Logger accept an optional `Write` target for testability, OR
- Use `std::io::Cursor` or buffer-based approach, OR
- Simply test the formatting logic in helper functions that return strings, then verify the output format

The simplest approach: extract the format logic into methods that return `String`, test those, and have the actual `info()`/`warn()`/`error()` methods call `eprintln!` with the formatted result.

### Previous Story Intelligence (Story 1.1)

- `main.rs` uses `ExitCode` return from `main()` with `Result<(), (u8, String)>` from `run()`
- `eprintln!` is used for error output in the `Err` branch of `main()`
- `cli.json` is already parsed and available after `Cli::parse()`
- The `run()` function currently returns `Result<(), (u8, String)>` — Logger integration means errors should be logged via Logger before returning the exit code
- Test structure: `tests/cli_tests.rs` -> `tests/e2e/mod.rs` -> `tests/e2e/cli_test.rs`

### Integration Points

- `main.rs`: Create `Logger::new(cli.json)` after parsing CLI, pass `&logger` to handlers
- Handler signature changes: `fn handle_validate(spec: &str, logger: &Logger) -> Result<(), (u8, String)>`
- Error branch in `main()`: use `logger.error()` instead of `eprintln!()`

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Logging] — Logger struct, redaction, JSON/text modes
- [Source: _bmad-output/planning-artifacts/architecture.md#Log Key-Value Conventions] — Consistent log keys table
- [Source: _bmad-output/planning-artifacts/architecture.md#Process Patterns] — Logger passed as `&Logger` parameter
- [Source: _bmad-output/planning-artifacts/architecture.md#Anti-Patterns] — No `println!`/`eprintln!`, always use Logger
- [Source: _bmad-output/planning-artifacts/epics.md#Story 1.2] — Acceptance criteria, FR coverage

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Created `src/lib.rs` to expose logging module for test access — binary crate uses `use restium::logging::Logger`
- Logger struct with `info()`, `warn()`, `error()` methods and `format_line()` for testability
- Text mode: `[LEVEL] message key=value` format to stderr
- JSON mode: single-line JSON with `level`, `message`, and kv fields via `serde_json`
- Secret redaction: 10 sensitive key patterns, case-insensitive `contains` matching
- URL redaction: simple string-based query parameter parsing, no external URL library
- Refactored `main.rs`: `run()` replaced with `execute(command, &logger)`, CLI parsed once in `main()`
- Error path now uses Logger (respects `--json` flag for error output)
- 18 new tests: 7 e2e (text/JSON mode, error output) + 8 redaction unit tests + 4 URL redaction tests + warn level test
- Timestamp field in JSON mode deferred — not needed until reconciliation stories add time-sensitive operations
- All 28 tests pass, zero clippy warnings, cargo fmt clean
- Code review fixes: replaced unwrap_or_default with safe fallback in format_json, added #[doc(hidden)] to format_line, added warn level test

### File List

- `src/lib.rs` (new — exposes logging module for testing)
- `src/logging/mod.rs` (new — Logger struct, redaction, JSON/text formatting)
- `src/main.rs` (modified — integrated Logger, refactored execute function)
- `tests/logging_test.rs` (new — 18 logging and redaction tests)
- `CHANGELOG.md` (modified — added logging entries)
