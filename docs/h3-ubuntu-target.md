# H3 Ubuntu Target Notes

当前边缘设备主目标已经从 `T113 BusyBox` 调整为 `全志 H3 + Ubuntu`。

## 为什么切换主目标

- Ubuntu on H3 更接近标准 Linux 运行环境
- 具备更高概率直接复用：
  - systemd
  - glibc
  - `/opt/luminitor/current` 目录结构
  - 本地 HTTP / reload / 日志流程
- 可以更快得到“真实设备在线并可展示”的结果

## 当前建议路线

1. 优先拿到 H3 Ubuntu 的 SSH 终端
2. 先运行最小探针，再运行 `luminitor-agent` 最小版
3. 验证：
   - `systemctl status luminitor`
   - `/healthz`
   - `/v1/snapshot`
   - reload
4. 稳定后再逐步恢复 MQTT / plugins

## 当前脚本

- [deploy-h3-ubuntu.ps1](../scripts/deploy-h3-ubuntu.ps1)
- [remote-snapshot-summary.ps1](../scripts/remote-snapshot-summary.ps1)
- [run-arm-probe-matrix.ps1](../scripts/run-arm-probe-matrix.ps1)

## 当前现实

- 还没有拿到 H3 Ubuntu 的终端
- 因此目前展示面里真正在线的是：
  - Windows 本机替代节点
  - Ubuntu x86_64 VM
- T113 目前作为 ABI 诊断支线存在
