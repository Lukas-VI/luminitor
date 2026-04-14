# Local Server Demo

当前仓库已经支持把本机临时作为完整服务端，包含：

- MQTT Broker
- Node-RED
- Luminitor Hub Beta
- 本机 agent
- T113 远端探针状态接入

## 先准备

1. 构建必要组件：

```powershell
cargo build -p local-mqtt-broker -p luminitor-agent -p demo-dashboard
```

2. 准备 Node-RED 运行时：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-local-nodered-demo.ps1
```

## 启动整套 demo

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

如果只想做一次限时 smoke：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1 -DurationSeconds 15
```

## 启动后你应该看到什么

- Node-RED 编辑器：
  - `http://127.0.0.1:1880`
- Node-RED 设备接口：
  - `http://127.0.0.1:1880/luminitor/devices`
- Hub 页面：
  - `http://127.0.0.1:9580`
- Hub 聚合接口：
  - `http://127.0.0.1:9580/api/dashboard`
- Hub 单设备接口：
  - `http://127.0.0.1:9580/api/device?name=factory-a%2Fedge-node-01`
- Hub 安装包下载：
  - `http://127.0.0.1:9580/packages/luminitor-ubuntu-x86_64-production.tar.gz`

当前 `run-local-server-demo.ps1` 默认不会主动退出，会持续保持：

- Broker 在线
- Node-RED 在线
- Hub 在线
- 本机 agent 推送中

需要停止时，直接在运行窗口 `Ctrl+C`。

如果你只想单独查看 Hub，而不想拉起整套服务，也可以用：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-demo-dashboard.ps1 -ConfigPath .\examples\dashboard\server-demo.toml
```

## 当前 Node-RED 在做什么

Node-RED 现在不是空跑，它已经加载了本地节点包：

- `node-red-contrib-luminitor`
- 节点：`luminitor-summary`

当前 flow 会：

1. 订阅 `luminitor/+/+/#`
2. 把 Luminitor MQTT payload 归一化成设备摘要
3. 合并 `status` 与 `metrics`，避免不同主题互相覆盖
4. 存进 Node-RED 全局上下文
5. 通过 `GET /luminitor/devices` 暴露给外部系统

这意味着 Hub 现在不是只读本机直连 agent，也可以直接消费 Node-RED 的聚合结果。

## 如何验证 demo 成功

至少要看到：

- `Node-RED /luminitor/devices` 返回非空设备列表
- `Hub /api/dashboard` 返回：
  - `packages`
  - `devices`
  - `online_count`
- `Hub /packages/<artifact>` 可直接下载当前 bundle
- 当前默认会看到：
  - `factory-a/edge-node-01` 在线
  - `t113-probe` 以错误态显示当前阻塞信息
