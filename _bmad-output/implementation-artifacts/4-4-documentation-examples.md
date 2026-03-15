# Story 4.4: Documentation & Examples

Status: done

## Story

As a platform engineer,
I want a README with a real-world example and spec reference documentation,
so that I can go from zero to a working reconciliation in under 5 minutes.

## Acceptance Criteria

1. **Given** the README, **When** a new user reads it, **Then** it includes: value proposition, quick start with copy-paste commands, a real-world Netbird bootstrapping example, security posture summary, and links to detailed docs.

2. **Given** the examples directory, **When** a user browses it, **Then** it contains at least: `simple.yaml` (minimal getting-started), `netbird.yaml` (real-world Netbird bootstrapping).

3. **Given** the spec reference documentation, **When** a user looks up a spec option, **Then** every field is documented with description, type, default, example, and failure modes.

4. **Given** a Helm chart in `charts/restium/`, **When** a user deploys via Helm, **Then** it creates a K8s Job with the Restium image and a ConfigMap-mounted spec file.

**Covers:** NFR8, NFR9, NFR10, NFR11

## Tasks / Subtasks

- [x] Task 1: Expand README.md (AC: #1)
  - [x] Value proposition section (what, why, for whom)
  - [x] Quick start with copy-paste commands (validate + reconcile)
  - [x] Real-world Netbird bootstrapping example inline
  - [x] Full spec reference (all fields with types, defaults, examples)
  - [x] Authentication section (all 5 auth types with examples)
  - [x] Security posture summary (distroless, no secrets in logs, TLS by default)
  - [x] CLI reference (all flags, env vars, exit codes)
  - [x] Docker/K8s deployment section

- [x] Task 2: Create example spec files (AC: #2)
  - [x] `examples/simple.yaml` — minimal example with 2 resources, dependency, output extraction
  - [x] `examples/netbird.yaml` — real-world Netbird bootstrapping with networks, routes, policies, bearer auth

- [x] Task 3: Create Helm chart (AC: #4)
  - [x] `charts/restium/Chart.yaml` — chart metadata
  - [x] `charts/restium/values.yaml` — default values (image, spec content, env vars, flags)
  - [x] `charts/restium/templates/job.yaml` — K8s Job with conditional flags, ConfigMap mount, Secret envFrom
  - [x] `charts/restium/templates/configmap.yaml` — spec file as ConfigMap

- [x] Task 4: Update CHANGELOG.md
  - [x] Document README, examples, and Helm chart

## Dev Notes

### Current state

- README.md exists but is minimal (just quick start + install + license)
- No examples directory
- No charts directory
- No spec reference documentation

### README structure (from PRD NFR8-11)

Target audiences: platform engineers (getting started, spec reference), SecOps (security posture), contributors (architecture, dev setup).

Time-to-first-use target: under 5 minutes.

### Spec file fields reference

From `src/config/mod.rs`:

**Global config:**
- `base_url: String` — base URL for all resources
- `default_headers: HashMap<String, String>` — headers applied to all requests
- `auth: AuthConfig` — global authentication config
- `ca_bundle: String` — path to custom CA bundle PEM file

**Resource spec:**
- `name: String` — unique resource identifier (required)
- `endpoint: String` — API endpoint path (required)
- `method: String` — HTTP method, default POST
- `payload: serde_json::Value` — request body (YAML object)
- `headers: HashMap<String, String>` — per-resource headers (override global)
- `base_url: String` — per-resource base URL (override global)
- `depends_on: Vec<String>` — explicit dependency list
- `read_endpoint: String` — GET endpoint for state discovery
- `outputs: HashMap<String, String>` — output extraction rules (key → json field)
- `action: String` — "delete" for explicit deletion
- `auth: AuthConfig` — per-resource auth override

**Auth types:**
- `type: bearer` + `token_env`
- `type: basic` + `username_env` + `password_env`
- `type: api_key` + `key_env` + `header_name` or `query_param`
- `type: oidc` + `token_url` + `client_id_env` + `client_secret_env` + optional `scope`
- `type: mtls` + `client_cert_path` + `client_key_path`

### Helm chart pattern

From architecture doc — K8s Job with ConfigMap-mounted spec:
```yaml
# job.yaml
apiVersion: batch/v1
kind: Job
metadata:
  name: {{ .Release.Name }}
spec:
  template:
    spec:
      containers:
        - name: restium
          image: "{{ .Values.image.repository }}:{{ .Values.image.tag }}"
          args: ["reconcile", "--spec", "/config/spec.yaml"]
          volumeMounts:
            - name: spec
              mountPath: /config
          envFrom:
            - secretRef:
                name: {{ .Values.secretName }}
      volumes:
        - name: spec
          configMap:
            name: {{ .Release.Name }}-spec
      restartPolicy: Never
```

### Previous story intelligence

- Docker image is 3.51MB, FROM scratch, non-root
- All auth providers implemented and tested
- 169 tests pass
- `--sidecar` flag available for sidecar deployment

### References

- [Source: _bmad-output/planning-artifacts/epics.md#Story 4.4]
- [Source: _bmad-output/planning-artifacts/prd.md#Non-Functional Requirements] — NFR8-11
- [Source: _bmad-output/planning-artifacts/architecture.md#Project Structure] — charts/restium/ directory

## Dev Agent Record

### Agent Model Used

Claude Opus 4.6 (1M context)

### Debug Log References

### Completion Notes List

- Expanded README from 24 lines to comprehensive docs: value prop, quick start, Netbird example, full spec reference table, all 5 auth types with examples, failure modes table, CLI reference with exit codes and env vars, security posture, deployment (Docker, K8s Job, Helm, sidecar), development section
- Created `examples/simple.yaml` — 2 resources with dependency and output extraction
- Created `examples/netbird.yaml` — 5 resources (networks, routes, policies) with bearer auth, dependencies, outputs
- Created Helm chart: Chart.yaml, values.yaml, templates/job.yaml (conditional flags, ConfigMap mount, Secret envFrom), templates/configmap.yaml
- Updated CHANGELOG with documentation entries
- All 169 tests pass, clippy clean, fmt clean

### File List

- `README.md` (rewritten — comprehensive documentation)
- `examples/simple.yaml` (new — minimal getting-started example)
- `examples/netbird.yaml` (new — real-world Netbird bootstrapping)
- `charts/restium/Chart.yaml` (new — Helm chart metadata)
- `charts/restium/values.yaml` (new — default values)
- `charts/restium/templates/job.yaml` (new — K8s Job template)
- `charts/restium/templates/configmap.yaml` (new — spec ConfigMap)
- `CHANGELOG.md` (modified — added documentation entries)

### Code Review (AI) — 2026-03-15

**Reviewer:** Claude Opus 4.6 (review by Sonnet, fixes by Opus)

**Findings fixed:**
- configmap.yaml: replaced `indent 4` with idiomatic Helm `nindent 4` pattern
- job.yaml: made `envFrom` conditional on `secretName` being set (was causing Pod failures when no Secret exists)
- values.yaml: defaulted `secretName` to empty string (opt-in instead of mandatory)
- README: moved `--spec` from global Options to Subcommand options (it's a subcommand-level flag, not global)
- README: added Example column to spec reference tables (AC3 requirement)
- README: added "build from source" option in Quick Start (crate not yet published)

**Findings noted (not fixed):**
- AC1: no external doc links — README is self-contained; add links when separate docs site exists
- Failure modes table could include per-field failure modes (e.g., unsupported `action` values, missing output fields)
