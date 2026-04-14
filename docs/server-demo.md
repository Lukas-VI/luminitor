# Local Server Demo

当前仓库支持把本机临时拉成完整服务端：

- MQTT Broker
- Node-RED
- Luminitor Hub
- 本机 agent

默认交付演示面不包含 `T113` 诊断节点；如需边缘诊断，请单独使用 `edge-diagnostics.toml`。

## 先准备

1. 构建和同步 Node-RED 运行时：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-local-nodered-demo.ps1
```

2. 启动整套 demo：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

如果只想跑一次限时自测：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1 -DurationSeconds 15
```

## 访问地址

- Node-RED 编辑器：`http://127.0.0.1:1880`
- Node-RED 设备接口：`http://127.0.0.1:1880/luminitor/devices`
- Node-RED 告警接口：`http://127.0.0.1:1880/luminitor/alerts`
- Hub 页面：`http://127.0.0.1:9580`
- Hub 聚合接口：`http://127.0.0.1:9580/api/dashboard`
- Hub 单设备接口：`http://127.0.0.1:9580/api/device?name=windows-local`
- Hub 告警接口：`http://127.0.0.1:9580/api/alerts`
- Hub 安装包下载：`http://127.0.0.1:9580/packages/luminitor-ubuntu-x86_64-production.tar.gz`

## Node-RED 在这里做什么

当前 Node-RED 已加载本地节点包 `node-red-contrib-luminitor`，包含：

- `luminitor-summary`
- `luminitor-device-state`
- `luminitor-alerts`

默认 flow 会：

1. 订阅 `luminitor/+/+/#`
2. 把 MQTT payload 归一化成标准事件
3. 合并 `status` 与 `metrics`，形成设备状态
4. 基于离线、CPU、内存和磁盘规则生成告警
5. 通过 HTTP feed 暴露给 Hub

## 如何验证成功

至少要看到：

- `GET /luminitor/devices` 返回非空设备列表
- `GET /luminitor/alerts` 在阈值触发时返回告警
- `GET /api/dashboard` 返回：
  - `packages`
  - `devices`
  - `alerts`
  - `online_count`
- `GET /packages/<artifact>` 可以直接下载包

## 单独查看 Hub

如果只想单独起 Hub：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-demo-dashboard.ps1 -ConfigPath .\examples\dashboard\server-demo.toml
```

如需把 `T113` 诊断节点一起展示：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-demo-dashboard.ps1 -ConfigPath .\examples\dashboard\edge-diagnostics.toml
```
