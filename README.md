# Luminitor

Luminitor 是一个面向虚拟机、边缘设备、工控机和大量异构终端的轻量级主机性能监视器。当前实现采用 Rust workspace，默认走 `Agent + Broker + Consumer` 模式：

- 设备侧只部署单个 `luminitor-agent`
- 通过 `MQTT` 主动推送到 Broker，方便接入 Node-RED
- 同时暴露本地 `HTTP` 和 `WebSocket` 用于健康检查、快照查看和实时流
- 支持外部进程插件，便于扩展温度、电话卡、串口、工业协议等采集项

## 现在能不能下放生产测试

可以，但当前阶段更准确的定位是：

- `生产试点`
- `灰度验证`
- `受控客户环境测试`

而不是“完整商用成品平台”。

当前最稳妥的架构不是传统重型 C/S，而是：

`客户机 agent -> MQTT Broker -> Node-RED / 数据库 / 告警系统`

这意味着：

- 服务器端当前主要是 `Broker + Consumer`
- 客户机端当前主要是 `Luminitor Agent`
- 项目还没有完整的 Hub、租户、远程策略下发、自动升级与完整运维后台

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

7. 生成客户试点安装包：

安装包输出目录：

```text
dist/packages
```

当前会生成：

- `luminitor-windows-production.zip`
- `luminitor-ubuntu-x86_64-production.tar.gz`
- `luminitor-busybox-armv7-diagnostics.tar.gz`
- `SHA256SUMS.txt`

8. 生成客户交付目录：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\export-customer-handoff.ps1
```

输出目录：

```text
dist/customer-handoff
```

其中会包含：

- `packages/`：可直接分发的安装包与校验和
- `docs/`：试点部署与演示说明
- `config/`：Windows / Ubuntu x86_64 起始配置
- `scripts/`：本地服务端演示脚本

## 生产试点推荐拓扑

当前推荐的试点部署方式：

1. 一台公网或内网 Ubuntu x86_64 服务器
2. 在服务器上部署 MQTT Broker
3. 可选部署 Node-RED / 时序库存储 / 告警系统
4. 每台 Windows / Ubuntu 客户机运行一个 `luminitor-agent`
5. 客户机主动连 Broker，不要求服务端反向探测客户端

对公网环境，当前推荐优先级：

1. `域名 + 有效 TLS 证书 + mqtt.tls = true`
2. `VPN / 专线 / 内网 + mqtt.tls = false`
3. `直接公网 IP + 明文 MQTT`

第 3 种只建议短期测试，不建议长期生产。

详细说明见 [production-pilot.md](docs/production-pilot.md)。

## 服务器怎么配

当前项目现在已经有两种“服务端”形态：

1. `最小服务端`
   - MQTT Broker
   - Node-RED
   - 适合当前生产试点
2. `Hub Beta`
   - 本项目内置的轻量 Web 后台
   - 用于统一查看设备、安装包和当前状态

当前最推荐的试点形态是：

`MQTT Broker + Node-RED + Luminitor Hub`

各自职责：

- `Broker`：接收客户机 agent 推送
- `Node-RED`：消费、归一化、联动告警/数据库
- `Hub`：设备总览、试点展示、安装包管理、状态可视化

当前项目本身不是完整企业后台，所以服务器建议至少具备：

- MQTT Broker
- Node-RED 或其他消费端
- 可选数据库 / 告警系统

当前项目能直接接入的最小服务器模型：

- 一台公网 Ubuntu x86_64 服务器
- Broker 监听：
  - `1883` 内网试点
  - `8883` 公网 TLS
- Node-RED 监听：
  - `1880`

服务器侧你现在主要要准备的是：

- 公网 IP 或域名
- Broker 用户名 / 密码
- 如果用 TLS，证书必须是客户端系统信任的有效证书

## 装完之后下一步做什么

如果你已经把 agent 装到 Windows 或 Ubuntu 客户机上，下一步不是“结束”，而是按下面顺序验收：

1. 在客户机本地验证 agent：

- `Windows`
  - `Invoke-RestMethod http://127.0.0.1:9466/healthz`
  - `Invoke-RestMethod http://127.0.0.1:9466/v1/snapshot`
- `Ubuntu`
  - `curl http://127.0.0.1:9466/healthz`
  - `curl http://127.0.0.1:9466/v1/snapshot`

2. 在服务器侧验证 Broker 是否收到数据：

- 主题：
  - `luminitor/{site}/{device_id}/status`
  - `luminitor/{site}/{device_id}/metrics/{collector}`

3. 在 Node-RED 或 Hub 中验证设备是否出现。

4. 修改一次配置并执行 reload，确认设备不会进入坏状态。

5. 对外发包时，优先直接交付：

- `dist/customer-handoff/packages/luminitor-windows-production.zip`
- `dist/customer-handoff/packages/luminitor-ubuntu-x86_64-production.tar.gz`
- `dist/customer-handoff/packages/SHA256SUMS.txt`

## 公网 IP / 域名怎么配

当前客户端配置只需要知道 Broker 地址，不需要知道 Node-RED 地址。

推荐两种填法：

1. 用域名：

```toml
[mqtt]
enabled = true
host = "broker.example.com"
port = 8883
tls = true
username = "device_user"
password = "replace_me"
```

2. 用内网或 VPN 地址：

```toml
[mqtt]
enabled = true
host = "10.0.0.10"
port = 1883
tls = false
username = "device_user"
password = "replace_me"
```

说明：

- 如果你直接填公网 IP 且使用 `tls = true`，当前阶段并不推荐。
- 更稳妥的是用域名并挂有效证书，或者先走 VPN/内网。

## Windows 客户机怎么配

推荐配置模板：

- [windows-production-public.toml](examples/config/windows-production-public.toml)

推荐部署路径：

- 程序：`C:\Program Files\Luminitor`
- 配置：`C:\ProgramData\Luminitor\luminitor.toml`

推荐部署步骤：

1. 解压 `luminitor-windows-production.zip`

2. 把 `config\luminitor.toml` 改成你的服务器地址、用户名、密码。

3. 从解压目录执行安装服务：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\install-service.ps1 -BundleRoot .
```

4. 验证：

```powershell
Invoke-RestMethod http://127.0.0.1:9466/healthz
Invoke-RestMethod http://127.0.0.1:9466/v1/snapshot
```

验证通过后再看服务器侧：

- Broker 是否收到 `status`
- Node-RED 是否出现该设备
- Hub 页面是否出现该设备

5. 如需卸载：

```powershell
powershell -ExecutionPolicy Bypass -File .\packaging\windows\uninstall-service.ps1
```

## Ubuntu x86 客户机怎么配

推荐配置模板：

- [ubuntu-x86-production-public.toml](examples/config/ubuntu-x86-production-public.toml)

推荐部署路径：

- 程序：`/opt/luminitor/current`
- 日志：`/opt/luminitor/shared/logs`
- service：`/etc/systemd/system/luminitor.service`

推荐部署方式有两种：

1. 使用预编译 bundle 安装：

```bash
tar -xzf luminitor-ubuntu-x86_64-production.tar.gz
cd luminitor-ubuntu-x86_64-production
sudo sh scripts/install.sh
```

2. 如果你仍然需要源码远端部署或已有现成 Ubuntu 构建机，才使用：

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\deploy-ubuntu.ps1 `
  -RemoteHost <ubuntu-ip> `
  -User root `
  -Password <password> `
  -ConfigPath .\examples\config\ubuntu-x86-production-public.toml `
  -InstallRust
```

安装完成后验证：

```bash
systemctl status luminitor --no-pager
curl http://127.0.0.1:9466/healthz
curl http://127.0.0.1:9466/v1/snapshot
```

如需回滚到上一版：

```bash
sudo sh scripts/rollback.sh
```

验证通过后再看服务器侧：

- Broker 是否收到 `status`
- Node-RED 是否出现该设备
- Hub 页面是否出现该设备

## 本机服务端 demo 怎么跑

当前仓库已经支持把本机临时当作完整服务端：

- MQTT Broker
- Node-RED
- Hub Beta
- 一个本机 agent

准备 Node-RED：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-local-nodered-demo.ps1
```

启动整套 demo：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

启动后可访问：

- Node-RED 编辑器：`http://127.0.0.1:1880`
- Node-RED 设备接口：`http://127.0.0.1:1880/luminitor/devices`
- Hub 页面：`http://127.0.0.1:9580`
- Hub 聚合接口：`http://127.0.0.1:9580/api/dashboard`
- Hub 单设备接口：`http://127.0.0.1:9580/api/device?name=<device-name>`
- Hub 安装包下载：`http://127.0.0.1:9580/packages/<artifact-name>`

详细说明见 [server-demo.md](docs/server-demo.md)。

如果只想做一次限时自测：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1 -DurationSeconds 15
```

## Node-RED 在这里到底做什么

当前本地 Node-RED demo 已经接了一个本地自定义节点包：

- 节点包：`node-red-contrib-luminitor`
- 节点：`luminitor-summary`

它的作用是：

- 接收 `luminitor/+/+/#` 主题
- 将 Luminitor 的 MQTT payload 归一化并合并成设备摘要对象
- 存到 Node-RED 全局上下文
- 通过 `GET /luminitor/devices` 暴露给外部系统

这意味着 Node-RED 不只是“看一下调试输出”，而是已经能作为一个实用后端示例：

- 用于接客户机信息
- 用于后续接数据库 / 告警 / HTTP 集成

## 服务端部署最小步骤

如果你要先做最小试点，当前推荐的服务端顺序是：

1. 起 MQTT Broker
2. 起 Node-RED
3. 起 Hub
4. 再让客户机接入

如果只想先在本机验证，就直接跑：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

如果想做真正服务器部署，当前你至少需要：

- 一台 Ubuntu x86_64 服务器
- 一个 MQTT Broker
- 一个 Node-RED 实例
- 可选启用 Hub 页面

## 客户机怎么接服务器

最核心就是这几个字段：

- `device.site`
- `device.device_id`
- `mqtt.host`
- `mqtt.port`
- `mqtt.tls`
- `mqtt.username`
- `mqtt.password`

其中：

- `device_id` 必须全局唯一
- `site` 用于逻辑分组，比如客户名、工厂名、区域名
- 每台客户机只要能连上 Broker，就能开始推送

当前 MQTT 主题固定为：

- `luminitor/{site}/{device_id}/status`
- `luminitor/{site}/{device_id}/metrics/{collector}`

## 当前阶段做不到什么

如果你的要求是“现在就面向客户即开即用、零培训、零二次封装”，当前项目还没完全达到。

当前还缺：

- 完整 Hub / 后台管理控制台
- 面向客户的一键安装器
- 完整远程配置下发
- 自动升级 / 回滚
- 设备签名 / 证书链自定义配置
- 完整租户/权限模型

但它现在已经能支持：

- 生产试点
- 受控环境客户验证
- 小规模部署
- 与既有 MQTT / Node-RED 体系对接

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

生产试点模板：

- [windows-production-public.toml](examples/config/windows-production-public.toml)
- [ubuntu-x86-production-public.toml](examples/config/ubuntu-x86-production-public.toml)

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

- [build-release-bundles.ps1](scripts/build-release-bundles.ps1)：生成 Windows 与 Ubuntu x86_64 预编译客户包，以及 BusyBox 诊断包
- [build-linux-release-local.ps1](scripts/build-linux-release-local.ps1)：通过本机 `zig + cargo-zigbuild` 生成 Ubuntu x86_64 Linux release
- [setup-zig-toolchain.ps1](scripts/setup-zig-toolchain.ps1)：把 Zig 和 `cargo-zigbuild` 安装到 `E:\Tools\luminitor`
- [export-customer-handoff.ps1](scripts/export-customer-handoff.ps1)：导出面向客户的交付目录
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
  - 开发机已额外打通 Ubuntu x86_64 预编译 release 产物生成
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
- 当前页面能力：
  - 安装包列表与直接下载
  - 单设备 JSON 查询
  - Node-RED 聚合设备源接入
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
