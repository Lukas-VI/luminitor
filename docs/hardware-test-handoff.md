# Hardware / VM Test Handoff

当需要把 Luminitor 从本地 smoke 提升到真实虚拟机、边缘设备或工控机验证时，请按下面信息准备终端。

## 建议提供的信息

- 设备类型：虚拟机 / 工控机 / 边缘盒子 / 普通 Windows 或 Linux 主机
- 操作系统与版本
- CPU 架构：`x86_64` / `arm64`
- 可用连接方式：
  - `ssh`
  - `WinSCP`
  - 远程 PowerShell
  - 串口控制台
- 目标网络环境：
  - 是否能访问 MQTT broker
  - 是否存在 NAT / 代理 / 防火墙
  - 是否允许开放本地 HTTP 端口

## 我会在远端优先验证的内容

- 二进制启动与后台常驻
- `HTTP /healthz` 与 `/v1/snapshot`
- MQTT 出站连通性与主题格式
- 插件进程拉起、超时、失败退避
- reload 后配置切换
- 长时间运行的 CPU / RSS / 句柄变化

## 建议的远端目录结构

```text
/opt/luminitor
  ├─ luminitor-agent
  ├─ demo-plugin
  ├─ luminitor.toml
  └─ logs/
```

Windows 可对应为：

```text
C:\Program Files\Luminitor
C:\ProgramData\Luminitor
```

## 如果你准备好终端

把以下内容发给我即可：

- 连接方式
- 地址与端口
- 用户名
- 初始工作目录
- 目标设备是 Windows 还是 Linux
- 是否已有 MQTT broker 可接入
