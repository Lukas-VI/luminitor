# Luminitor Active Tasks

## Priority Now

### P0. Repo-local build stability
- [x] Keep cargo mirror project-scoped
- [x] Add `rsproxy` helper scripts
- [x] Add a clean build path for dashboard and ARM diagnostics under dedicated target dirs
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
- [x] Add simple auto-refresh timestamp and version badge
- [x] Add local server demo chain: broker + Node-RED + Hub + local agent
- [x] Add Node-RED device feed into Hub
- [x] Split stable server demo from edge diagnostics dashboard config
- [x] Add Node-RED alerts feed into Hub
- [ ] Add screenshot/export step for future demos

## Secondary

### P5. Packaging
- [x] Windows local bundle
- [x] Ubuntu x86_64 prebuilt bundle
- [x] Dist manifest with SHA256 for each artifact
- [x] Customer-facing release bundle with minimal docs and example configs
- [x] One-command customer handoff export
- [x] Bundle smoke/uninstall scripts for Windows and Ubuntu
- [ ] H3 Ubuntu armhf bundle

### P5.1 Production pilot
- [x] Server-side public deployment guide
- [x] Windows customer pilot guide
- [x] Ubuntu x86 customer pilot guide
- [x] Public broker / domain / TLS recommendations and validation checklist
- [x] One-command package export for customer handoff

### P6. Documentation hygiene
- [x] `plan.md`
- [x] `session-summary.md`
- [x] `cross-compile-armv7.md`
- [x] `production-pilot.md`
- [x] `edge-diagnostics.md`
- [x] README rewritten as usage-first document
- [ ] H3 Ubuntu runtime/deploy note
- [ ] Short "how to demo" note

## Current Blockers

- T113 still segfaults even with minimal Rust probe
- No H3 Ubuntu terminal/session attached yet
- Hub beta still lacks auth, config push and upgrade workflow
- Customer bundles still lack full TUI configurator
- Local demo chain still needs one more stabilization pass around Node-RED startup/query timing
