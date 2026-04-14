# Session Summary

## 2026-04-12

- Ubuntu `192.168.31.135`
  - deployed and running via systemd
  - `/healthz` and `/v1/snapshot` confirmed
- T113 `192.168.137.247`
  - SSH reachable
  - `armv7l + glibc 2.25`
  - minimal `arm-probe` still segfaults
- Tooling
  - portable PuTTY tools in `E:\Tools\luminitor\putty`
  - repo-local cargo mirror switched to rsproxy scripts
  - temporary web dashboard added
- Recent commits
  - `3ec959c` deployment/remote validation
  - `24c59a5` armv7 cross-build probes
- Current demo
  - Windows local node visible in dashboard with CPU/memory/disk
  - Ubuntu node visible in dashboard through `ssh_exec`
  - T113 node visible in dashboard as current segfault blocker
- Current blockers
  - T113 ABI / runtime compatibility
  - no stable on-device runnable Rust probe yet
- Next actions
  - keep repo-local mirror only
  - continue T113 ABI diagnostics ladder
  - reduce T113 feature surface and/or sysroot mismatch

## 2026-04-14

- Local server demo
  - added `Broker + Node-RED + Hub + local agent` runnable chain
  - Node-RED runtime is now reproducible from repo files plus `npm ci`
  - Hub can now ingest Node-RED aggregated device feed
- Verified locally
  - `GET http://127.0.0.1:1880/luminitor/devices` returned merged device summary
  - `GET http://127.0.0.1:9580/api/dashboard` returned packages plus online/error devices
  - current visible state:
    - `factory-a/edge-node-01` online via Node-RED
    - `t113-probe` shown as timeout/error state
- Recent commits
  - `66a868e` production pilot docs
  - `ff3b2bd` beta bundles and hub api
  - `5c3e845` local server demo and nodered hub feed
  - `f2e6817` prebuilt ubuntu bundles and hub downloads
- Packaging
  - local Zig + `cargo-zigbuild` path now builds `x86_64-unknown-linux-gnu`
  - Ubuntu x86_64 production bundle now contains prebuilt `luminitor-agent` and `demo-plugin`
  - added `dist/customer-handoff` export path
- Hub
  - added direct package download route
  - added single-device JSON route
- Delivery cleanup
  - README rewritten to usage-first structure
  - Node-RED runtime now uses template flows and target runtime dir
  - stable demo dashboard split from edge diagnostics
  - added Node-RED alerts flow and Hub alerts API
- Current blockers
  - T113 still not runnable for agent workload
  - H3 Ubuntu target not attached yet
- Next actions
  - keep hardening Hub beta into real control plane
  - continue T113 ABI diagnostics and H3 onboarding
