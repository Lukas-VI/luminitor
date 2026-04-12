# Luminitor

Luminitor 是一个面向虚拟机、边缘设备、工控机和大量异构终端的轻量级主机性能监视器。当前实现采用 Rust workspace，默认走 `Agent + Broker + Consumer` 模式：

- 设备侧只部署单个 `luminitor-agent`
- 通过 `MQTT` 主动推送到 Broker，方便接入 Node-RED
- 同时暴露本地 `HTTP` 和 `WebSocket` 用于健康检查、快照查看和实时流
- 支持外部进程插件，便于扩展温度、电话卡、串口、工业协议等采集项

## 当前已实现

- Rust workspace 工程结构
- 统一指标 schema 与 `luminitor.toml` 配置模型
- 系统采集器：
  - CPU
  - 内存 / Swap
  - 磁盘容量
  - 网络累计吞吐
  - 主机信息
  - 进程摘要
- HTTP API：
  - `GET /healthz`
  - `GET /v1/snapshot`
  - `GET /v1/config`
  - `POST /v1/reload`
- WebSocket：
  - `GET /ws/live`
- MQTT 输出：
  - 状态主题：`luminitor/{site}/{device_id}/status`
  - 指标主题：`luminitor/{site}/{device_id}/metrics/{collector}`
  - collector 级 payload、状态 retain、离线有界缓冲
- 外部插件协议：
  - `stdio + NDJSON`
  - 启动握手 manifest
  - 按需 collect
  - demo plugin 示例
- 部署与集成示例：
  - Node-RED flow
  - Linux systemd service
  - Windows Service 安装/卸载脚本
  - Ubuntu 远端部署脚本
  - BusyBox 远端最小部署脚本

## 工程结构

```text
.
├─ crates/
│  ├─ core
│  ├─ collectors-platform
│  ├─ collectors-system
│  ├─ transport-mqtt
│  ├─ transport-httpws
│  ├─ plugin-host
│  ├─ plugin-sdk
│  └─ luminitor-agent
├─ examples/
│  ├─ config
│  ├─ demo-plugin
│  └─ nodered
└─ packaging/
   ├─ linux
   └─ windows
```

## 快速开始

1. 构建：

```powershell
cargo build --workspace
```

2. 启动 agent：

```powershell
target\debug\luminitor-agent.exe --config examples\config\luminitor.toml
```

3. 查看健康状态：

```powershell
Invoke-RestMethod http://127.0.0.1:9466/healthz
```

4. 查看实时快照：

```powershell
Invoke-RestMethod http://127.0.0.1:9466/v1/snapshot
```

5. 运行本地集成 smoke：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\smoke-local-stack.ps1
```

6. 生成部署 bundle：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\build-release-bundles.ps1
```

## 配置说明

示例配置见 [examples/config/luminitor.toml](examples/config/luminitor.toml)。

关键字段：

- `device.site` / `device.device_id`：MQTT 主题路径和设备标识
- `collector.interval_secs`：采集周期
- `collector.heartbeat_secs`：状态心跳周期
- `mqtt.enabled`：启用 MQTT 推送
- `http.bind`：本地 HTTP/WS 监听地址
- `plugins`：外部进程插件定义
- `config_version`：启动时按配置内容生成，用于 status / MQTT batch

说明：

- 示例插件路径当前按 Windows 调试构建填写为 `target/debug/demo-plugin.exe`
- Linux 下请改成 `target/debug/demo-plugin`
- 插件支持 `restart_limit`、`restart_backoff_secs`、`cooldown_secs`

## 插件协议

插件与 agent 通过标准输入输出交换 JSON 行协议：

- 插件启动后先发 `manifest`
- agent 发 `collect`
- 插件回 `metrics`
- agent 停止时发 `shutdown`

参考实现见 [examples/demo-plugin/src/main.rs](examples/demo-plugin/src/main.rs)。

## Node-RED 接入

导入 [examples/nodered/flow.json](examples/nodered/flow.json) 即可订阅：

```text
luminitor/+/+/metrics/+
```

默认 flow 会把收到的 payload 直接输出到 debug 面板。

## 本地测试环境

仓库内已经带了本地 MQTT 测试环境：

- [local-mqtt-broker](tools/local-mqtt-broker/src/main.rs)：基于 `rumqttd` 的本地 broker 包装器
- [mqtt-capture](tools/mqtt-capture/src/main.rs)：本地 MQTT 订阅抓包工具
- [rumqttd.toml](examples/test/rumqttd.toml)：本地 broker 配置
- [smoke-local-stack.ps1](scripts/smoke-local-stack.ps1)：一键验证 HTTP、reload、plugin、MQTT 主链路
- [hardware-test-handoff.md](docs/hardware-test-handoff.md)：后续 VM / 边缘设备 / 工控机联调所需信息

该脚本会自动：

- 构建 workspace
- 启动本地 MQTT broker
- 启动 MQTT 抓包器
- 启动 agent
- 验证 `/healthz`、`/v1/snapshot`、`/v1/reload`
- 验证 HTTP 重绑与 MQTT topic 捕获

## 外部工具安装策略

- 缺失调试或部署工具时，优先安装便携版到 `E:\Tools\luminitor`
- 不把调试工具默认装到 `C:\`
- 当前已落地的便携工具目录：
  - `E:\Tools\luminitor\putty\plink.exe`
  - `E:\Tools\luminitor\putty\pscp.exe`

## 仓库内镜像策略

- 当前镜像策略已经改为“仅对本仓库生效”
- 使用脚本：
  - [use-rsproxy-project.ps1](scripts/use-rsproxy-project.ps1)
  - [restore-project-mirror.ps1](scripts/restore-project-mirror.ps1)
  - [test-project-mirror.ps1](scripts/test-project-mirror.ps1)
- 不修改你全局的 cargo / rustup 配置

## 部署与远端脚本

- [build-release-bundles.ps1](scripts/build-release-bundles.ps1)：生成 Windows 本机替代包、Ubuntu source bundle、BusyBox 部署模板
- [deploy-ubuntu.ps1](scripts/deploy-ubuntu.ps1)：上传源码包并在 Ubuntu 远端构建、注册 systemd
- [deploy-busybox.ps1](scripts/deploy-busybox.ps1)：上传最小二进制和配置到 BusyBox 设备
- [remote-health-check.ps1](scripts/remote-health-check.ps1)：远端进程、`/healthz`、`/v1/snapshot` 检查
- [collect-logs.ps1](scripts/collect-logs.ps1)：打包并拉取远端日志
- [smoke-windows-service.ps1](scripts/smoke-windows-service.ps1)：本机 Windows service 回归
- [build-armv7-diagnostics.ps1](scripts/build-armv7-diagnostics.ps1)：T113 ABI 诊断梯度入口
- [show-project-build-env.ps1](scripts/show-project-build-env.ps1)：查看当前仓库镜像和工具链状态
- [setup-armv7-cross-ubuntu.ps1](scripts/setup-armv7-cross-ubuntu.ps1)：Ubuntu 远端 Zig/zigbuild 准备
- [build-armv7-via-ubuntu.ps1](scripts/build-armv7-via-ubuntu.ps1)：通过 Ubuntu 远端交叉编译 `armv7`
- [patch-armv7-loader.ps1](scripts/patch-armv7-loader.ps1)：修正 ARM ELF loader
- [run-demo-dashboard.ps1](scripts/run-demo-dashboard.ps1)：运行临时 Web 展示面板

## 真实目标状态

- Ubuntu VM `192.168.31.135`
  - 实测系统为 `Ubuntu 22.04`
  - 已完成真实远端部署
  - 已通过 `/healthz` 和 `/v1/snapshot`
  - 已通过 systemd 常驻验证
- T113 BusyBox `192.168.137.247`
  - 已完成 SSH 接入与平台探测
  - 已确认是 `armv7l`
  - 已完成 `armv7` 交叉编译与下发尝试
  - 当前阻塞点是最小 `arm-probe` 也会 `Segmentation fault`

## 临时展示面

- Web 面板工具在 [demo-dashboard](tools/demo-dashboard/src/main.rs)
- 设备清单在 [devices.toml](examples/dashboard/devices.toml)
- 当前展示对象：
  - 本机 Windows 替代节点
  - Ubuntu VM
  - T113 probe 状态
- 当前展示效果：
  - Windows 本机可显示 CPU / 内存 / 磁盘摘要
  - Ubuntu 可通过 `ssh_exec` 显示在线与最近 snapshot 时间
  - T113 当前明确显示 probe 仍然段错
- Win10 VM `192.168.31.152`
  - 当前未开放 SSH
  - 本轮继续用本机替代 Windows 验证

## v0.2 契约

- HTTP：
  - `GET /healthz`
  - `GET /v1/snapshot`
  - `GET /v1/config`
  - `POST /v1/reload`
- WebSocket：
  - `GET /ws/live`
- MQTT：
  - `luminitor/{site}/{device_id}/status`
  - `luminitor/{site}/{device_id}/metrics/{collector}`
- 输出模型：
  - HTTP / WS 使用全量 `SnapshotV1`
  - MQTT 使用 `CollectorBatchV1`
  - 状态主题使用 `StatusV1`

## 后续方向

- 增加 `armv7` 交叉编译链，打通 T113 真机部署
- 在真实 Mosquitto / EMQX / Node-RED 组合上补一次端到端回归
- 增加温度、风扇、SMART、GPU 等平台采集器
- 增加电话卡、串口、Modbus 等工业插件示例
- 补充配置签名、插件签名、审计日志
- 视需求扩展最小 hub 与远程配置下发
