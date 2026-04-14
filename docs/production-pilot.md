# Production Pilot Guide

## 当前项目现在能做什么

当前 Luminitor 已经可以用于：

- Windows 与 Ubuntu x86 设备的生产试点
- 设备主动向公网或内网 MQTT Broker 推送状态和指标
- 本地 HTTP 健康检查与快照查看
- 与 Node-RED / 时序库存储 / 自定义消费端联动

当前最适合的部署模式是：

`客户端设备 -> MQTT Broker(公网/内网) -> Node-RED/数据库/告警系统`

如果你现在要做“先把整套东西跑起来”，推荐顺序不是先上公网，而是：

1. 本机完整 demo
2. 局域网 / 内网试点
3. 公网 TLS 试点

## 当前不建议直接当“完整成品平台”的部分

目前还没有：

- 完整 Hub/控制台
- 远程配置下发
- 完整租户/权限体系
- 客户端安装器签名与自动升级
- 自定义 CA / 设备证书链配置

所以当前定位应是：

- `生产试点`
- `灰度环境`
- `受控客户现场验证`

不是“零配置大规模商用正式版”。

## 公网服务器建议

建议服务器至少承担以下角色之一：

1. MQTT Broker
2. Node-RED
3. 时序数据库 / 日志系统

最低可用组合：

- 一台公网 Ubuntu x86_64 服务器
- 一个 MQTT Broker
- 一个 Node-RED 实例

如果你要看“当前项目安装之后到底怎么用”，建议把服务端理解成三步：

1. 先把 Broker 起起来
2. 再把 Node-RED 起起来
3. 最后让客户机 agent 连上来

当前 Luminitor Hub 可作为附加展示层，不是替代 Broker 的消息通道。

## 服务端最小安装顺序

如果你现在就要开始做试点，请按这个顺序：

1. 先部署 MQTT Broker
2. 再部署 Node-RED
3. 再部署或启动 Luminitor Hub
4. 最后让 Windows / Ubuntu 客户机接入

顺序不要反过来。

原因很简单：

- agent 的主数据平面先要有 Broker
- Node-RED 需要先连上 Broker 才能消费
- Hub 当前是展示/控制面，不是消息主通道

## 端口建议

- MQTT 明文内网试点：`1883`
- MQTT TLS 公网试点：`8883`
- Node-RED Web：`1880`
- Luminitor 客户机本地 HTTP：默认只监听 `127.0.0.1:9466`

## 当前推荐公网方式

优先级从高到低：

1. 域名 + 有效 TLS 证书 + `mqtt.tls = true`
2. VPN / 专线 / 内网 + `mqtt.tls = false`
3. 直接公网 IP + 明文 MQTT

第 3 种只建议临时实验，不建议长期生产使用。

## 客户端上线前检查

- 设备能否访问 Broker 主机和端口
- Broker 用户名/密码是否正确
- 设备 ID 是否唯一
- 本地 HTTP 端口是否被占用
- 如果启用 TLS，Broker 证书是否是系统信任链可识别的证书

## 安装之后要验证什么

无论 Windows 还是 Ubuntu 客户机，安装之后必须至少完成这四步：

1. 本地 health：
- `/healthz`
2. 本地 snapshot：
- `/v1/snapshot`
3. Broker 收包：
- `status`
- 至少一个 `metrics/{collector}`
4. Node-RED / Hub 是否看到设备

如果只装了服务、没做这四步，你并不能确认它真的可用。

## 本机先行验证是推荐动作

如果你还没有正式服务器，先在本机跑一遍完整服务端 demo 是最稳的：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-local-nodered-demo.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

这样你可以先确认：

- Broker 正常
- Node-RED 正常
- Hub 正常
- agent 能上报
- Node-RED 和 Hub 都能看到设备

## 本机服务端 demo

当前仓库已经带了一个本机服务端 demo：

- 本地 MQTT Broker
- 本地 Node-RED
- 本地 Hub
- 本机 agent

启动步骤：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\setup-local-nodered-demo.ps1
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\run-local-server-demo.ps1
```

可访问：

- Node-RED 编辑器：`http://127.0.0.1:1880`
- Node-RED 设备接口：`http://127.0.0.1:1880/luminitor/devices`
- Hub 页面：`http://127.0.0.1:9580`
- Hub API：`http://127.0.0.1:9580/api/dashboard`

当前本机 demo 已经实测打通：

- Node-RED 会汇总并合并 `status` 与 `metrics`
- Hub 会直接显示 Node-RED 聚合后的设备摘要
- T113 当前会以错误态显示，而不是 silent failure

这套 demo 现在就是最直接的“安装后你应该看到什么”的参考。

## 当前可交付安装包

当前客户试点包会输出到：

```text
dist/packages
```

当前可见产物：

- `luminitor-windows-production.zip`
- `luminitor-ubuntu-x86_64-production.tar.gz`
- `luminitor-busybox-armv7-diagnostics.tar.gz`
- `SHA256SUMS.txt`
- `dist/customer-handoff/`

其中：

- `windows-production.zip` 适合作为客户 Windows 试点包
- `ubuntu-x86_64-production.tar.gz` 当前已经是预编译 Linux x86_64 交付包
- `busybox-armv7-diagnostics.tar.gz` 当前仍用于边缘诊断，不属于正式客户包

## Ubuntu x86_64 客户机

当前项目提供两种路径：

1. 预编译 bundle 直接安装
2. 源码远端构建部署

当前推荐优先使用第 1 种。

### 预编译 bundle 安装

开发机执行：

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -File .\scripts\build-release-bundles.ps1
```

把 `dist/packages/luminitor-ubuntu-x86_64-production.tar.gz` 分发到目标机，然后执行：

```bash
tar -xzf luminitor-ubuntu-x86_64-production.tar.gz
cd luminitor-ubuntu-x86_64-production
sudo sh scripts/install.sh
```

如需回滚：

```bash
sudo sh scripts/rollback.sh
```

## Windows 客户机建议目录

- 程序：`C:\Program Files\Luminitor`
- 配置：`C:\ProgramData\Luminitor\luminitor.toml`

## Ubuntu x86 客户机建议目录

- 程序：`/opt/luminitor/current`
- 日志：`/opt/luminitor/shared/logs`
- service：`/etc/systemd/system/luminitor.service`
