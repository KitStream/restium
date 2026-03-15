# Story 1.1: Project Scaffold & CLI Skeleton

Status: done

## Story

As a platform engineer,
I want a working `restium` binary with `reconcile` and `validate` subcommands,
so that I have a functional CLI entry point with proper flags and exit codes.

## Acceptance Criteria

1. **Given** the Restium binary is built, **When** the user runs `restium --help`, **Then** it displays available subcommands (`reconcile`, `validate`) and global flags (`--json`, `--sidecar`, `--insecure-tls`). Each subcommand also accepts `--spec <path>` (visible via `restium <subcommand> --help`).

2. **Given** the user runs `restium reconcile --spec <path>` or `restium validate --spec <path>`, **When** the spec file does not exist, **Then** the process exits with code 2 and an error message indicating the file was not found.

3. **Given** any global flag (e.g. `--json`), **When** the equivalent `RESTIUM_*` environment variable is set (e.g. `RESTIUM_JSON=true`), **Then** the flag value is picked up from the environment variable.

4. **Given** the project scaffold, **When** built with `cargo build --release`, **Then** it produces a statically-linkable binary following the Initium Cargo.toml patterns (opt-level="z", LTO, panic=abort).

**Covers:** FR28, FR30, FR33, FR35

## Tasks / Subtasks

- [x] Task 1: Clean up Cargo.toml dependencies (AC: #4)
  - [x] Remove `reqwest`, `tokio`, and `anyhow` — architecture mandates synchronous-only with `ureq` and `Result<(), String>` error handling
  - [x] Verify remaining deps: `clap` v4, `serde` v1, `serde_json` v1, `serde_yaml` v0.9, `ureq` v2
  - [x] Ensure `cargo build --release` succeeds with cleaned deps

- [x] Task 2: Implement CLI with clap derive (AC: #1, #3)
  - [x] Define `Cli` struct with `#[derive(Parser)]` in `src/main.rs`
  - [x] Add global flags: `--json` (`RESTIUM_JSON`), `--sidecar` (`RESTIUM_SIDECAR`), `--insecure-tls` (`RESTIUM_INSECURE_TLS`)
  - [x] Define `Commands` enum with `Reconcile` and `Validate` subcommands
  - [x] Both subcommands take `--spec <path>` (required, `RESTIUM_SPEC`)
  - [x] Use clap `env` feature for automatic `RESTIUM_*` env var support

- [x] Task 3: Implement spec file existence check (AC: #2)
  - [x] In both `reconcile` and `validate` handlers, check if spec file exists at the provided path
  - [x] If file doesn't exist, print error to stderr: `"Error: spec file not found: '<path>'"` and exit with code 2
  - [x] Use `std::process::exit(2)` for validation/input errors

- [x] Task 4: Implement stub subcommand handlers (AC: #1, #2)
  - [x] `validate` handler: check file exists, print placeholder success message to stderr, exit 0
  - [x] `reconcile` handler: check file exists, print placeholder success message to stderr, exit 0
  - [x] Both handlers return `Result<(), String>` — `main()` catches `Err` and exits with code 1

- [x] Task 5: Implement exit code logic (AC: #2, #4)
  - [x] Exit 0: success
  - [x] Exit 1: runtime error (reconciliation failure)
  - [x] Exit 2: input/validation error (bad spec, missing file)
  - [x] `main()` catches errors and calls `std::process::exit()` with correct code

- [x] Task 6: Create `bin/` directory and verify Makefile (AC: #4)
  - [x] Ensure `mkdir -p bin` is run before `cp` in Makefile build target
  - [x] Verify `make lint`, `make test`, `make build` all pass

- [x] Task 7: Write CLI tests (AC: #1, #2, #3)
  - [x] Create `tests/e2e/cli_test.rs` (following architecture test layout)
  - [x] Create `tests/e2e/mod.rs` to declare test modules
  - [x] Test: `--help` output contains `reconcile` and `validate`
  - [x] Test: `--help` output contains `--json`, `--spec`, `--sidecar`, `--insecure-tls`
  - [x] Test: `validate --spec nonexistent.yaml` exits with code 2
  - [x] Test: `reconcile --spec nonexistent.yaml` exits with code 2
  - [x] Test: `validate --spec <valid-file>` exits with code 0
  - [x] Test: env var `RESTIUM_JSON=true` is picked up (verify via `--help` or behavior)
  - [x] Use `std::process::Command` to invoke the built binary in tests

- [x] Task 8: Create initial project files (AC: #4)
  - [x] Create `CHANGELOG.md` with initial "Unreleased" section
  - [x] Create `README.md` with minimal project description
  - [x] Ensure `.gitignore` covers `target/`, `bin/`

- [x] Task 9: Validate full pipeline (AC: #4)
  - [x] Run `cargo fmt`
  - [x] Run `cargo clippy -- -D warnings` with zero warnings
  - [x] Run `cargo test` — all tests pass
  - [x] Run `cargo build --release` — binary produced

## Dev Notes

### Architecture Compliance

- **Error handling:** Use `Result<(), String>` with `.map_err()` for context. Do NOT use `anyhow` — remove it from Cargo.toml.
- **No println!():** Story 1.1 is the only story allowed to use `eprintln!()` for error output. Starting from Story 1.2, all output goes through the custom `Logger`. For now, use `eprintln!()` for errors and minimal status messages.
- **No async:** Remove `tokio` and `reqwest` from Cargo.toml. The architecture mandates synchronous-only code with `ureq`.
- **Module style:** Use directory-style modules (`mod.rs`) for all new modules. Story 1.1 only modifies `main.rs` — no new modules needed yet.
- **Test location:** All tests in `tests/` directory — no inline `#[cfg(test)]` modules.
- **Anti-patterns (forbidden):** `unwrap()` or `expect()` in non-test code; `println!()` for output; hardcoded URLs or credentials.

### Cargo.toml Dependency Corrections

The current `Cargo.toml` has dependencies that conflict with the architecture:

| Dependency | Action | Reason |
|---|---|---|
| `reqwest` | **REMOVE** | Architecture mandates `ureq` v2 (synchronous). No async HTTP. |
| `tokio` | **REMOVE** | No async runtime. Synchronous-only design. |
| `anyhow` | **REMOVE** | Architecture uses `Result<(), String>` with `.map_err()` (Initium pattern). |
| `clap` | Keep | v4 with derive + env features ✓ |
| `serde` | Keep | v1 with derive ✓ |
| `serde_json` | Keep | v1 ✓ |
| `serde_yaml` | Keep | v0.9 ✓ |
| `ureq` | Keep | v2 with tls, no default-features ✓ |

### CLI Design Reference

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "restium", about = "A declarative reconciling REST client")]
struct Cli {
    #[arg(long, env = "RESTIUM_JSON", help = "Enable structured JSON log output")]
    json: bool,

    #[arg(long, env = "RESTIUM_SIDECAR", help = "Keep process alive after completion")]
    sidecar: bool,

    #[arg(long, env = "RESTIUM_INSECURE_TLS", help = "Skip TLS certificate verification")]
    insecure_tls: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Converge API state to match the spec
    Reconcile {
        #[arg(long, env = "RESTIUM_SPEC", help = "Path to YAML spec file")]
        spec: String,
    },
    /// Validate spec file without making API calls
    Validate {
        #[arg(long, env = "RESTIUM_SPEC", help = "Path to YAML spec file")]
        spec: String,
    },
}
```

### Exit Code Convention

| Code | Meaning | When |
|---|---|---|
| 0 | Success | All operations completed |
| 1 | Runtime error | Reconciliation failure, HTTP errors |
| 2 | Input/validation error | Missing spec file, invalid YAML, broken references, cycles |

### Test Approach

Use `std::process::Command` to invoke the compiled binary for e2e CLI tests. This tests the actual binary behavior including exit codes, stdout/stderr output, and env var handling.

```rust
use std::process::Command;

fn restium_cmd() -> Command {
    Command::new(env!("CARGO_BIN_EXE_restium"))
}
```

The `CARGO_BIN_EXE_restium` env var is automatically set by `cargo test` to point to the compiled binary.

### Existing Infrastructure (Already Set Up)

These files already exist and should NOT be recreated:
- `Cargo.toml` — edit to remove wrong deps, don't replace
- `Makefile` — works, but `build` target needs `mkdir -p bin/` added
- `Dockerfile` — works as-is
- `.github/workflows/ci.yml` — works as-is
- `.github/workflows/release.yml` — works as-is
- `.gitignore` — works as-is

### Project Structure Notes

- Story 1.1 scope is limited to `src/main.rs` and test files
- No new `src/` modules — Logger, config, auth etc. come in later stories
- The `bin/` directory is created by the Makefile build target (add `mkdir -p bin/` before `cp`)

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Core Architectural Decisions] — Error handling, exit codes, CLI framework
- [Source: _bmad-output/planning-artifacts/architecture.md#Implementation Patterns] — Naming, anti-patterns, module style
- [Source: _bmad-output/planning-artifacts/architecture.md#Project Structure] — Complete directory structure, test organization
- [Source: _bmad-output/planning-artifacts/epics.md#Story 1.1] — Acceptance criteria, FR coverage
- [Source: _bmad-output/planning-artifacts/prd.md#CLI Tool Specific Requirements] — Command structure, flags, env vars

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Removed `reqwest`, `tokio`, `anyhow` from Cargo.toml per architecture (sync-only, `Result<(), String>`)
- Implemented clap derive CLI with `Cli` struct, `Commands` enum, global flags, and env var support
- Error handling uses `Result<(), (u8, String)>` tuple to carry exit codes — code 2 for input errors, code 1 for runtime errors
- Used `ExitCode` return from `main()` instead of `std::process::exit()` for cleaner control flow
- 9 e2e tests covering help output, exit codes, file existence, and env var pickup
- Added `mkdir -p bin` to Makefile build target
- Created CHANGELOG.md and README.md
- All checks pass: `cargo fmt`, `cargo clippy -- -D warnings`, `cargo test` (9/9), `cargo build --release`
- Release binary size: 410K (macOS)

### File List

- `Cargo.toml` (modified — removed reqwest, tokio, anyhow)
- `Cargo.lock` (modified — regenerated after dependency changes)
- `src/main.rs` (modified — full CLI implementation)
- `Makefile` (modified — added mkdir -p bin)
- `tests/cli_tests.rs` (new — top-level test entry point)
- `tests/e2e/mod.rs` (new — e2e module declaration)
- `tests/e2e/cli_test.rs` (new — 10 CLI e2e tests)
- `CHANGELOG.md` (new — initial changelog)
- `README.md` (new — minimal project description)
