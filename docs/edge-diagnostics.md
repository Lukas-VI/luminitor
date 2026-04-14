# Edge Diagnostics

本文件专门记录边缘平台和 ARM 诊断，不放入主 README。

## 当前范围

- `T113 / BusyBox / armv7`
- 后续 `H3 Ubuntu armhf`

## 当前状态

- `T113` 已完成 SSH 接入与平台探测
- 已确认：
  - `armv7l`
  - `glibc 2.25`
- 当前阻塞：
  - 最小 Rust probe 仍会 `Segmentation fault`
  - 问题已收敛到 ABI / 运行时兼容，而不是 Luminitor 业务逻辑

## 当前相关脚本

- [scripts/build-armv7-diagnostics.ps1](../scripts/build-armv7-diagnostics.ps1)
- [scripts/build-armv7-via-ubuntu.ps1](../scripts/build-armv7-via-ubuntu.ps1)
- [scripts/patch-armv7-loader.ps1](../scripts/patch-armv7-loader.ps1)
- [scripts/run-arm-probe-matrix.ps1](../scripts/run-arm-probe-matrix.ps1)

## 当前诊断路径

1. `probe-c`
2. `arm-probe`
3. `arm-probe-std`
4. `demo-plugin`
5. `luminitor-agent`

## 展示面说明

- 默认交付演示面不包含 `T113`
- 如需看诊断状态，使用：
  - [examples/dashboard/edge-diagnostics.toml](../examples/dashboard/edge-diagnostics.toml)

## 目标

- 不阻塞 `Windows x64` 与 `Ubuntu x86_64` 试点交付
- 保留 ARM 适配链，后续进入 `H3 Ubuntu armhf`
