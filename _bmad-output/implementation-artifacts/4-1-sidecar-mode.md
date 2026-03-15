# Story 4.1: Sidecar Mode

Status: done

## Story

As a platform engineer,
I want to run Restium with `--sidecar` to keep the process alive after reconciliation,
so that I can deploy it as a K8s sidecar container that doesn't cause pod restarts after completing its work.

## Acceptance Criteria

1. **Given** the `--sidecar` flag is set, **When** reconciliation completes successfully, **Then** the process stays alive (blocks indefinitely) instead of exiting.

2. **Given** the `--sidecar` flag is set, **When** reconciliation fails, **Then** the process stays alive (blocks indefinitely) — it does not exit with an error code.

3. **Given** the `--sidecar` flag is not set, **When** reconciliation completes, **Then** the process exits normally with the appropriate exit code (0 or 1).

4. **Given** the `RESTIUM_SIDECAR=true` environment variable is set, **When** the binary starts, **Then** sidecar mode is enabled (same as `--sidecar` flag).

**Covers:** FR29

## Tasks / Subtasks

- [x] Task 1: Add `--sidecar` flag to CLI (AC: #3, #4)
  - [x] Add `sidecar: bool` field to `Cli` struct with `#[arg(long, env = "RESTIUM_SIDECAR")]`
  - [x] Pass sidecar flag through to `execute()` function
  - [x] Note: The `--sidecar` flag was previously declared but removed (see CHANGELOG "Removed" section) — re-added with actual implementation

- [x] Task 2: Implement sidecar blocking in main.rs (AC: #1, #2)
  - [x] After `execute()` returns (success or error), if sidecar is true, log the result but do NOT exit
  - [x] Block indefinitely using `std::thread::park()` (simplest approach — no busy-wait, no channel overhead)
  - [x] Log a message before blocking: `logger.info("Sidecar mode: process will stay alive", &[])`
  - [x] On success: log reconciliation success, then block
  - [x] On failure: log the error (as currently), then block instead of returning error exit code

- [x] Task 3: Write e2e tests (AC: #1, #2, #3, #4)
  - [x] Test: `--sidecar` flag appears in `--help` output
  - [x] Test: `RESTIUM_SIDECAR` env var is accepted
  - [x] Test: without `--sidecar`, reconcile exits normally (already covered by existing tests)
  - [x] Test: with `--sidecar`, process does NOT exit after reconciliation — spawn child process, wait briefly, check it's still running, then kill it
  - [x] Test: with `--sidecar`, failed reconciliation also keeps process alive

- [x] Task 4: Update CHANGELOG.md
  - [x] Add `--sidecar` flag under "Added" (re-implemented with actual blocking behavior)
  - [x] Remove the "Removed" entry about `--sidecar` since it's back

## Dev Notes

### Architecture

- **Module:** Changes only in `src/main.rs` — sidecar is a CLI/orchestration concern, not a library concern
- **Blocking strategy:** Use `std::thread::park()` — lightweight, no CPU usage, no external dependencies. The thread will never be unparked (intentional — K8s manages the pod lifecycle via SIGTERM)
- **Signal handling:** Not needed for MVP. When K8s sends SIGTERM, the default Rust behavior terminates the process. This is correct for a sidecar that has already completed its work.

### Current CLI struct (main.rs:12-26)

```rust
struct Cli {
    #[arg(long, env = "RESTIUM_JSON")]
    json: bool,
    #[arg(long, env = "RESTIUM_INSECURE_TLS")]
    insecure_tls: bool,
    #[command(subcommand)]
    command: Commands,
}
```

Add `sidecar` field:
```rust
#[arg(long, env = "RESTIUM_SIDECAR", help = "Keep process alive after completion")]
sidecar: bool,
```

### Implementation pattern in main()

Current `main()` calls `execute()` and maps the result to an `ExitCode`. With sidecar:

```rust
fn main() -> ExitCode {
    let cli = Cli::parse();
    let logger = Logger::new(cli.json);

    let result = execute(cli.command, cli.insecure_tls, &logger);

    if cli.sidecar {
        match &result {
            Ok(()) => {}
            Err((_, message)) => logger.error(message, &[]),
        }
        logger.info("Sidecar mode: process will stay alive", &[]);
        std::thread::park();
        // unreachable — park blocks forever, K8s SIGTERM terminates
        ExitCode::SUCCESS
    } else {
        match result {
            Ok(()) => ExitCode::SUCCESS,
            Err((code, message)) => {
                logger.error(&message, &[]);
                ExitCode::from(code)
            }
        }
    }
}
```

### E2E test pattern for sidecar

Testing that a process stays alive requires spawning it as a child and checking it hasn't exited:

```rust
#[test]
fn sidecar_mode_keeps_process_alive() {
    let dir = tempfile::tempdir().expect("temp dir");
    let spec_path = dir.path().join("sidecar.yaml");
    std::fs::write(&spec_path, "global: {}").expect("write spec");

    let mut child = Command::new(env!("CARGO_BIN_EXE_restium"))
        .args(["--sidecar", "reconcile", "--spec", spec_path.to_str().unwrap()])
        .stderr(std::process::Stdio::piped())
        .spawn()
        .expect("spawn");

    // Give it time to complete reconciliation
    std::thread::sleep(std::time::Duration::from_millis(500));

    // Process should still be alive
    match child.try_wait().expect("try_wait") {
        None => { /* still running — correct! */ }
        Some(status) => panic!("sidecar process exited unexpectedly with {status}"),
    }

    child.kill().expect("kill");
}
```

### Previous story intelligence

- Story 3.6 established the `execute()` → `ExitCode` pattern in main.rs
- 162 tests pass as of last story completion
- CLI e2e tests use `Command::new(env!("CARGO_BIN_EXE_restium"))` pattern
- CHANGELOG has "Removed: `--sidecar` flag (was declared but never implemented)" — this must be updated

### Project Structure Notes

- Only `src/main.rs` needs modification (CLI flag + sidecar logic)
- Only `tests/e2e/cli_test.rs` needs new tests
- No new modules, no new dependencies

### References

- [Source: _bmad-output/planning-artifacts/epics.md#Story 4.1] — Acceptance criteria
- [Source: _bmad-output/planning-artifacts/architecture.md#CLI Framework] — clap derive with env feature
- [Source: _bmad-output/planning-artifacts/prd.md#CLI Tool Specific Requirements] — `--sidecar` flag description
- [Source: CHANGELOG.md#Removed] — `--sidecar` previously removed

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Added `--sidecar` flag to Cli struct with `RESTIUM_SIDECAR` env var support via clap derive
- Implemented sidecar blocking in `main()` using `std::thread::park()` — zero CPU, no dependencies
- On sidecar mode: errors are logged but process stays alive (no exit code)
- On success in sidecar mode: reconciliation completes, info log emitted, process parks
- 5 new e2e tests: help flag visibility, env var acceptance, success stays alive, failure stays alive, normal exit without flag
- Tests use `spawn()` + `try_wait()` + `kill()` pattern to verify process stays alive
- Updated CHANGELOG: added sidecar entry, removed "Removed" entry about sidecar
- `cargo fmt` applied (also fixed pre-existing formatting in other files)
- All 169 tests pass, clippy clean

### File List

- `src/main.rs` (modified — added `sidecar` CLI flag, sidecar blocking logic in `main()`)
- `tests/e2e/cli_test.rs` (modified — 5 new sidecar e2e tests)
- `CHANGELOG.md` (modified — added sidecar entry, removed old "Removed" entry)

### Code Review (AI) — 2026-03-15

**Reviewer:** Claude Opus 4.6 (review by Sonnet, fixes by Opus)

**Findings fixed:**
- `thread::park()` wrapped in `loop {}` to handle spurious wakeups (was a correctness issue)
- Added `logger.info("Reconciliation complete")` on success path before sidecar blocking message
- Removed empty `### Removed` section from CHANGELOG

**Findings noted (not fixed):**
- Sidecar failure test uses input-error path (code 2) not runtime-failure path (code 1) — would require mock HTTP server to test properly
- 500ms sleep in sidecar tests is a latent flakiness hazard on slow CI machines
