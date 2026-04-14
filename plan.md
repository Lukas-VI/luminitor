# Luminitor v0.2 Delivery Note

## 本阶段已完成

- 冻结最小对外接口：
  - `GET /healthz`
  - `GET /v1/snapshot`
  - `GET /v1/config`
  - `POST /v1/reload`
  - `GET /ws/live`
  - `luminitor/{site}/{device_id}/status`
  - `luminitor/{site}/{device_id}/metrics/{collector}`
- 将消息模型统一到 `luminitor-core`
  - `SnapshotV1`
  - `CollectorBatchV1`
  - `StatusV1`
  - `PluginManifestV1`
  - `PluginMetricsV1`
- MQTT 改为按 collector 分 topic 发布，不再发布整包 snapshot
- MQTT 状态消息使用 retain，指标消息不 retain
- HTTP / WS / MQTT 均具备可重建句柄
- `POST /v1/reload` 支持：
  - 重新装载配置
  - 变更时重建 HTTP 服务
  - 变更时重建 MQTT 客户端
  - 变更时重建插件 supervisor
  - 仅调度变化时重建 interval / heartbeat
- 插件治理已加入：
  - `restart_limit`
  - `restart_backoff_secs`
  - `cooldown_secs`
  - 启动失败和采集失败的统一退避
- 自动化测试从 `0` 提升到覆盖：
  - core 序列化与分组
  - mqtt topic / retain / buffer
  - plugin supervisor 退避与冷却
  - agent reload plan 判定

## 验收结果

- `cargo check --workspace` 通过
- `cargo test --workspace` 通过
- `cargo build --workspace` 通过
- `cargo build --workspace --release` 通过
- `scripts/smoke-local-stack.ps1` 通过
- 本地 smoke 验收目标：
  - `/healthz`
  - `/v1/snapshot`
  - `/v1/config`
  - `/v1/reload`
  - demo plugin 周期指标
  - reload 后 HTTP 重绑
- 本地 smoke 实测结果：
  - 初始 `/healthz` 正常
  - 初始 snapshot 含 demo plugin 指标
  - `POST /v1/reload` 后旧端口关闭
  - 新端口 `127.0.0.1:9477` 正常接管
  - 新插件周期配置生效
  - 本地 MQTT broker 能收到 `status` 与 `metrics/{collector}` 主题
- 真实 Ubuntu VM `192.168.31.135` 实测结果：
  - 远端系统实际自报为 `Ubuntu 22.04`，内核 `5.15.0-117-generic`
  - 远端安装 Rust 成功
  - 源码包远端编译成功
  - systemd service 已注册并运行
  - `/healthz` 正常
  - `/v1/snapshot` 返回有效数据
  - demo plugin 已被远端 service 拉起
- T113 `192.168.137.247` 实测结果：
  - SSH 可达且可执行命令
  - `uname -a` 确认为 `armv7l`
  - 运行时库确认为 `glibc 2.25`
  - `/opt`、`/root`、`/tmp` 可写
  - 无 `cargo` / `rustc` / `ldd`
  - 当前 `arm-probe` 最小 `armv7` Rust 二进制也会 `Segmentation fault`

## 当前已知限制

- HTTP / WS 仍定位为本地调试面，未引入远程 TLS 终止
- collector task 与 plugin supervisor 仍由主进程统一编排，没有拆成独立 OS 进程
- 当前本地 MQTT 验证已覆盖 `rumqttd + Node-RED + Hub` 端到端链路，但还没有在真实 Mosquitto / EMQX 公网部署上做回归
- T113 仍缺少可执行的 `armv7` Linux 二进制，尚未完成真机部署
- T113 更适合优先尝试 `armv7-unknown-linux-gnueabihf` 或兼容 `glibc 2.25` 的构建路线
- 当前已经排除“仅业务代码导致崩溃”的可能，问题收敛到交叉编译链 / ABI 兼容性
- Windows VM `192.168.31.152` 当前无远控入口，仍由本机替代验证
- 当前镜像策略已修正为“仓库内 rsproxy”，不再采用系统级镜像

## 部署矩阵

- Windows 本机替代：
  - 使用 `packaging/windows/install-service.ps1`
  - 使用 `scripts/smoke-windows-service.ps1`
- Ubuntu x86_64：
  - 使用 `scripts/build-release-bundles.ps1`
  - 使用 `scripts/deploy-ubuntu.ps1`
  - 使用 `scripts/remote-health-check.ps1`
  - 使用 `scripts/collect-logs.ps1`
- T113 BusyBox：
  - 使用 `scripts/deploy-busybox.ps1`
  - 当前前提是先拿到 `armv7` 可执行文件

## 工具安装策略

- 调试与部署工具默认安装到 `E:\Tools\luminitor`
- 当前已用到：
  - `E:\Tools\luminitor\putty\plink.exe`
  - `E:\Tools\luminitor\putty\pscp.exe`
- 不使用默认安装到 `C:\` 的全局方式作为首选

## 当前展示面

- 已新增临时 Web 面板 `tools/demo-dashboard`
- 当前设备接入方式：
  - Windows 本机：`direct_http`
  - Ubuntu：`ssh_exec` 拉取远端摘要
  - Node-RED：`feed_http` 拉取聚合设备接口
  - T113：`ssh_exec` 拉取 probe 状态
- 当前页面可清晰展示：
  - Node-RED 聚合后的设备摘要
  - Ubuntu 在线且有最近 snapshot 时间
  - T113 当前错误态或 segfault 状态

## 下一阶段建议

- 增加 `armv7` 交叉编译链，打通 T113 真机部署
  - 首选 `armv7` + `glibc 2.25` 兼容路线
  - 下一步优先改用更贴近目标板的 sysroot 或原生构建路线
- 在真实 Mosquitto / EMQX / Node-RED 组合上补一次公网/服务器端回归
- 引入快照/批次 schema 文档和 JSON 示例
- 增加平台传感器与工业插件样例
- 补充长期运行压测、句柄增长监控、断线恢复测试

## 2026-04-14 产品化进展

- 开发机已打通本机 `zig + cargo-zigbuild` 路线
- Ubuntu x86_64 客户包已改为预编译交付，不再要求客户机配置 Rust 构建环境
- Linux 安装脚本已支持版本目录与 `current` 链接
- 已增加 Linux 基础回滚脚本 `scripts/rollback.sh`
- Hub 已增加：
  - 安装包下载路由 `/packages/<artifact>`
  - 单设备接口 `/api/device?name=<device-name>`
- 已增加 `scripts/export-customer-handoff.ps1`
  - 输出 `dist/customer-handoff`
  - 统一收口 packages / docs / configs / demo scripts

## 2026-04-15 交付整治进展

- README 已重写为：
  - 项目介绍
  - 技术与结构
  - 安装与使用
  - Node-RED / Hub 示例
- Node-RED 运行目录已从仓库内 `userdir` 切换到 `target/node-red-runtime/userdir`
- 仓库保留可复现模板：
  - `tools/node-red-runtime/template/flows.base.json`
  - `tools/node-red-runtime/template/package.json`
- 默认 Hub 演示面已稳定收敛为：
  - `windows-local`
  - `nodered-local`
- 边缘诊断面分离到：
  - `examples/dashboard/edge-diagnostics.toml`
- Node-RED 告警链已加入：
  - `luminitor-device-state`
  - `luminitor-alerts`
  - `GET /luminitor/alerts`
- Hub 已加入：
  - `GET /api/alerts`
  - 侧边告警面板
- Windows / Ubuntu 交付包已补：
  - smoke 脚本
  - uninstall 脚本
  - 更一致的交付入口
