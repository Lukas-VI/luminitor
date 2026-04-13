# Luminitor Active Tasks

## Priority Now

### P0. Repo-local build stability
- [x] Keep cargo mirror project-scoped
- [x] Add `rsproxy` helper scripts
- [ ] Add a clean build path for dashboard and ARM diagnostics under dedicated target dirs
- [x] Add one script that prints the currently active project mirror/toolchain state

### P1. H3 Ubuntu primary edge target
- [ ] Add H3 Ubuntu config template
- [ ] Add H3 Ubuntu deployment script
- [ ] Add H3 Ubuntu remote health and snapshot summary script
- [ ] Add H3 Ubuntu validation checklist to docs
- [ ] Once terminal is available, deploy and validate:
  - process online
  - `/healthz`
  - `/v1/snapshot`
  - reload behavior
  - optional MQTT output

### P2. T113 ABI diagnostics side track
- [x] Add Rust minimal probe
- [x] Add Rust std probe
- [x] Add C probe source
- [ ] Add C probe remote runner
- [ ] Add a unified probe matrix runner that records:
  - binary type
  - interpreter path
  - exit code
  - stderr
  - `dmesg`
- [ ] Compare standard GNU vs Zig/glibc route results side-by-side
- [ ] Decide whether T113 remains supported in v1 or moves to deferred platform support

### P3. Minimal edge build profile
- [x] Make MQTT/plugins optional in `luminitor-agent`
- [ ] Add explicit `edge-minimal` build command/script
- [ ] Ensure `--no-default-features` path still exposes HTTP + core collectors
- [ ] Add minimal ARM config that disables MQTT/plugins by default

### P4. Demo surface
- [x] Add temporary Web dashboard
- [x] Add richer Ubuntu summary over SSH, not only health JSON
- [x] Add explicit "blocked / segfault / no agent" states for ARM devices
- [ ] Add simple auto-refresh timestamp and commit/version badge
- [ ] Add screenshot/export step for future demos

## Secondary

### P5. Packaging
- [x] Windows local bundle
- [x] Ubuntu x86_64 source/deploy bundle
- [ ] H3 Ubuntu armhf bundle
- [ ] Dist manifest with SHA256 for each artifact
- [ ] Customer-facing release bundle with minimal docs and example configs

### P5.1 Production pilot
- [ ] Server-side public deployment guide
- [ ] Windows customer pilot guide
- [ ] Ubuntu x86 customer pilot guide
- [ ] Public broker / domain / TLS recommendations and validation checklist
- [ ] One-command package export for customer handoff

### P6. Documentation hygiene
- [x] `plan.md`
- [x] `session-summary.md`
- [x] `cross-compile-armv7.md`
- [x] `production-pilot.md`
- [ ] H3 Ubuntu runtime/deploy note
- [ ] Short "how to demo" note

## Current Blockers

- T113 still segfaults even with minimal Rust probe
- No H3 Ubuntu terminal/session attached yet
- Dashboard currently shows Ubuntu health via `ssh_exec`, but not full metric summary
