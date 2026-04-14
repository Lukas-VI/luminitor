# Luminitor

Luminitor 是一个面向 Windows、Ubuntu、虚拟机、边缘设备和工控场景的轻量主机监视器。当前项目采用 `Agent + Broker + Consumer` 架构：

- 设备侧部署 `luminitor-agent`
- Agent 通过 `MQTT` 主动推送状态和指标
- 本地暴露 `HTTP` / `WebSocket` 用于健康检查、快照和实时查看
- `Node-RED` 和 `Hub` 负责聚合、告警和展示

当前仓库的交付重点是：

- `Windows x64` 试点安装包
- `Ubuntu x86_64` 试点安装包
- 本机可复现的 `Broker + Node-RED + Hub + Agent` 演示链

ARM 与 T113 仍处于诊断和后续适配阶段，细节见 [docs/edge-diagnostics.md](docs/edge-diagnostics.md)。

## 架构

```text
agent -> mqtt broker -> node-red -> hub/dashboard
   \-> local http/ws
```

固定接口：

- Agent HTTP
  - `GET /healthz`
  - `GET /v1/snapshot`
  - `GET /v1/config`
  - `POST /v1/reload`
- Agent WebSocket
  - `GET /ws/live`
- MQTT
  - `luminitor/{site}/{device_id}/status`
  - `luminitor/{site}/{device_id}/metrics/{collector}`
- Node-RED
  - `GET /luminitor/devices`
  - `GET /luminitor/alerts`
- Hub
  - `GET /api/dashboard`
  - `GET /api/device?name=...`
  - `GET /api/alerts`
  - `GET /packages/<artifact>`

## 仓库结构

```text
.
├─ crates/
│  ├─ core
│  ├─ collectors-platform
│  ├─ collectors-system
│  ├─ plugin-host
│  ├─ plugin-sdk
│  ├─ transport-httpws
│  ├─ transport-mqtt
│  └─ luminitor-agent
├─ examples/
│  ├─ config
│  ├─ dashboard
│  ├─ demo-plugin
│  └─ nodered
├─ nodered/
│  └─ node-red-contrib-luminitor
├─ packaging/
│  ├─ linux
│  └─ windows
├─ scripts/
└─ tools/
   ├─ demo-dashboard
   ├─ local-mqtt-broker
   └─ node-red-runtime
```

## 技术栈

- Rust workspace
- `sysinfo`：系统信息采集
- `rumqttc` / `rumqttd`：MQTT 客户端和本地测试 broker
- `axum`：Agent HTTP/WS 与 Hub API
- `rustls`：TLS
- `Node-RED`：聚合和告警
- 外部进程插件：`stdio + NDJSON`

## 快速开始

### 本地开发运行

```powershell
cargo build --workspace
target\debug\luminitor-agent.exe --config examples\config\luminitor.toml
```

检查：

```powershell
Invoke-RestMethod http://127.0.0.1:9466/healthz
Invoke-RestMethod http://127.0.0.1:9466/v1/snapshot
```

### 本地主链路 smoke

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\smoke-local-stack.ps1
```

### 本机完整服务端 demo

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

启动后可访问：

- Node-RED 编辑器：`http://127.0.0.1:1880`
- Node-RED 设备接口：`http://127.0.0.1:1880/luminitor/devices`
- Node-RED 告警接口：`http://127.0.0.1:1880/luminitor/alerts`
- Hub 页面：`http://127.0.0.1:9580`
- Hub API：`http://127.0.0.1:9580/api/dashboard`

## 打包与交付

生成试点安装包：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release-bundles.ps1
```

输出目录：

```text
dist/packages
```

主要产物：

- `luminitor-windows-production.zip`
- `luminitor-ubuntu-x86_64-production.tar.gz`
- `SHA256SUMS.txt`

生成面向客户的交付目录：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\export-customer-handoff.ps1
```

输出目录：

```text
dist/customer-handoff
```

## Windows 安装

1. 解压 `luminitor-windows-production.zip`
2. 编辑 `config\luminitor.toml`
3. 安装服务：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install-service.ps1 -BundleRoot .
```

4. 本地验证：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\smoke.ps1
```

5. 卸载：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\uninstall-service.ps1
```

## Ubuntu x86_64 安装

1. 解压 `luminitor-ubuntu-x86_64-production.tar.gz`
2. 编辑 `config/luminitor.toml`
3. 安装：

```bash
sudo sh scripts/install.sh
```

4. 本地验证：

```bash
sudo sh scripts/smoke.sh
```

5. 回滚：

```bash
sudo sh scripts/rollback.sh
```

6. 卸载：

```bash
sudo sh scripts/uninstall.sh
```

## 配置示例

最关键的字段：

- `device.site`
- `device.device_id`
- `collector.interval_secs`
- `mqtt.enabled`
- `mqtt.host`
- `mqtt.port`
- `mqtt.tls`
- `http.bind`

公网或域名 broker 示例：

```toml
[mqtt]
enabled = true
host = "broker.example.com"
port = 8883
tls = true
username = "device_user"
password = "replace_me"
```

内网示例：

```toml
[mqtt]
enabled = true
host = "10.0.0.10"
port = 1883
tls = false
username = "device_user"
password = "replace_me"
```

现成模板：

- [examples/config/windows-production-public.toml](examples/config/windows-production-public.toml)
- [examples/config/ubuntu-x86-production-public.toml](examples/config/ubuntu-x86-production-public.toml)

## Node-RED 与 Hub

当前 Node-RED 自定义节点包：

- `luminitor-summary`
- `luminitor-device-state`
- `luminitor-alerts`

当前告警规则：

- 设备离线
- CPU 超阈值
- 内存使用率超阈值
- 磁盘剩余空间低于阈值

默认 Hub 演示配置：

- [examples/dashboard/server-demo.toml](examples/dashboard/server-demo.toml)

边缘诊断面板配置：

- [examples/dashboard/edge-diagnostics.toml](examples/dashboard/edge-diagnostics.toml)

## 相关文档

- [docs/production-pilot.md](docs/production-pilot.md)
- [docs/server-demo.md](docs/server-demo.md)
- [docs/edge-diagnostics.md](docs/edge-diagnostics.md)
- [plan.md](plan.md)
- [docs/tasks.md](docs/tasks.md)
