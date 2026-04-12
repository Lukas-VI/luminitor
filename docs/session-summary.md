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
