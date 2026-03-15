# Story 4.2: Distroless Docker Image & Cross-Compilation

Status: done

## Story

As a platform engineer,
I want a tiny, zero-CVE Docker image for linux/amd64 and linux/arm64,
so that I can deploy Restium in security-hardened K8s environments.

## Acceptance Criteria

1. **Given** the Dockerfile, **When** built, **Then** it uses a multi-stage build with `FROM scratch` for the production image containing only the static binary.

2. **Given** the production image, **When** scanned for vulnerabilities, **Then** zero CVEs are reported (no OS packages, no shell, no package manager).

3. **Given** the release build, **When** cross-compiled, **Then** static binaries are produced for both `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl` (via Docker buildx with QEMU).

4. **Given** the production Docker image, **When** its size is measured, **Then** it is under 10MB.

**Covers:** FR35, FR36, NFR1, NFR7, NFR14

## Tasks / Subtasks

- [x] Task 1: Verify existing Dockerfile meets all ACs (AC: #1, #2, #3)
  - [x] Confirm multi-stage build: builder stage (`rust:1.88-alpine`) + production stage (`FROM scratch`)
  - [x] Confirm only the static binary + CA certs are copied to production image
  - [x] Confirm non-root user (USER 65534:65534)
  - [x] Confirm dependency caching layer (Cargo.toml/Cargo.lock pre-build)

- [x] Task 2: Build and verify Docker image locally (AC: #1, #4)
  - [x] Build the image: `docker build -t restium:test .`
  - [x] Verify image size is under 10MB: `docker images restium:test` — **3.51MB**
  - [x] Verify the binary runs: `docker run --rm restium:test --help` — shows all commands and flags

- [x] Task 3: Verify multi-arch support (AC: #3)
  - [x] Confirm release.yml uses `docker/build-push-action` with `platforms: linux/amd64,linux/arm64`
  - [x] Confirm QEMU is set up via `docker/setup-qemu-action@v3`

- [x] Task 4: Add Makefile cross-compilation targets (AC: #3)
  - [x] Add `make cross` target using cargo-zigbuild for local musl cross-compilation
  - [x] Add `make docker-multiarch` target for local multi-arch Docker builds

- [x] Task 5: Update CHANGELOG.md
  - [x] Document Docker image and cross-compilation setup

## Dev Notes

### What already exists

The Dockerfile, CI pipeline, and release workflow are already implemented:

- **Dockerfile**: Multi-stage build with `rust:1.88-alpine` builder and `FROM scratch` production. Includes CA certs, non-root user, dependency caching.
- **release.yml**: Multi-arch Docker builds (linux/amd64, linux/arm64) via `docker/build-push-action` with QEMU. Pushes to GHCR. Includes SBOM and provenance.
- **ci.yml**: lint + test + build on every PR and push to main.
- **Makefile**: Has `docker-build` and `docker-push` targets.

### Architecture note on cross-compilation

The architecture doc mentions `cargo-zigbuild` for local cross-compilation. The Docker build uses QEMU emulation instead (via `docker/setup-qemu-action`), which is the standard approach for multi-arch Docker images. Both approaches produce static musl binaries. `cargo-zigbuild` is useful for local development if someone wants to cross-compile without Docker.

### Makefile additions needed

```makefile
cross:
	cargo zigbuild --release --target x86_64-unknown-linux-musl
	cargo zigbuild --release --target aarch64-unknown-linux-musl

docker-multiarch:
	docker buildx build --platform linux/amd64,linux/arm64 -t restium:dev .
```

### Previous story intelligence

- Story 4.1 added `--sidecar` flag — no impact on Docker image
- Cargo.toml has release profile: opt-level="z", LTO, single codegen unit, stripped, panic=abort
- All 169 tests pass

### Project Structure Notes

- `Dockerfile` — already exists, may need minor adjustments
- `Makefile` — add cross-compilation targets
- `.github/workflows/release.yml` — already exists with multi-arch support

### References

- [Source: _bmad-output/planning-artifacts/architecture.md#Container Strategy]
- [Source: _bmad-output/planning-artifacts/architecture.md#Build Tooling]
- [Source: _bmad-output/planning-artifacts/epics.md#Story 4.2]

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Verified existing Dockerfile: multi-stage build, FROM scratch, CA certs, non-root user, dependency caching — all correct
- Built Docker image locally: 3.51MB (well under 10MB target)
- Verified binary runs in container: `--help` shows all commands and flags including `--sidecar`
- Verified release.yml multi-arch support: buildx + QEMU for linux/amd64,linux/arm64
- Added `make cross` and `make docker-multiarch` Makefile targets
- Updated CHANGELOG with Docker and cross-compilation entries
- All 169 tests pass, clippy clean

### File List

- `Makefile` (modified — added `cross` and `docker-multiarch` targets, updated .PHONY)
- `CHANGELOG.md` (modified — added Docker image and cross-compilation entries)

### Code Review (AI) — 2026-03-15

**Reviewer:** Claude Opus 4.6 (review by Sonnet, fixes by Opus)

**Findings fixed:**
- Added prerequisite comment to `make cross` target (requires cargo-zigbuild)
- Added usage comment to `docker-multiarch` target (needs --push or single-platform --load)

**Findings noted (not fixed):**
- AC2 (zero CVEs) has no scan evidence recorded — structurally sound (FROM scratch) but no trivy/grype output cited
- `rust:1.88-alpine` is a floating tag; consider pinning to digest for reproducible builds
- `perl` in builder stage may be unnecessary if openssl-libs-static is pre-compiled
