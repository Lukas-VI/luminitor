# Production Pilot Guide

## 当前项目现在能做什么

当前 Luminitor 已经可以用于：

- Windows 与 Ubuntu x86 设备的生产试点
- 设备主动向公网或内网 MQTT Broker 推送状态和指标
- 本地 HTTP 健康检查与快照查看
- 与 Node-RED / 时序库存储 / 自定义消费端联动

当前最适合的部署模式是：

`客户端设备 -> MQTT Broker(公网/内网) -> Node-RED/数据库/告警系统`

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

## Windows 客户机建议目录

- 程序：`C:\Program Files\Luminitor`
- 配置：`C:\ProgramData\Luminitor\luminitor.toml`

## Ubuntu x86 客户机建议目录

- 程序：`/opt/luminitor/current`
- 日志：`/opt/luminitor/shared/logs`
- service：`/etc/systemd/system/luminitor.service`
