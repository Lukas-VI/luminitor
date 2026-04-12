# ARMv7 Cross Compilation Notes

当前项目对 T113 的首选路线不是在本机 Windows 上硬下 Zig，而是：

1. 使用已接入的 Ubuntu x86_64 VM 作为交叉编译宿主
2. 在 Ubuntu 上安装 `gcc-arm-linux-gnueabihf`
3. 在 Ubuntu 上执行 Rust `armv7-unknown-linux-gnueabihf` 目标构建
4. 把产物拉回本机，再下发到 T113

## 为什么先走这条路线

- 本机下载 Zig 较慢
- Ubuntu 已具备：
  - 稳定 SSH 接入
  - `curl`
  - `apt`
  - 可远端执行
- 这条路线能最快得到可测试的 `armv7` 二进制

## 当前目标事实

- T113 平台：`armv7l`
- 运行时：`glibc 2.25`
- BusyBox 环境极简，无 `cargo` / `rustc` / `ldd`

## 当前脚本

- [setup-armv7-cross-ubuntu.ps1](../scripts/setup-armv7-cross-ubuntu.ps1)
  - 在 Ubuntu 上安装 ARM GNU 交叉工具链
  - 添加 Rust 目标 `armv7-unknown-linux-gnueabihf`
- [build-armv7-via-ubuntu.ps1](../scripts/build-armv7-via-ubuntu.ps1)
  - 上传源码包到 Ubuntu
  - 远端执行交叉编译
  - 下载 `luminitor-agent` 和 `demo-plugin` 的 `armv7` 产物
- [patch-armv7-loader.ps1](../scripts/patch-armv7-loader.ps1)
  - 在必要时直接修正 ELF `PT_INTERP`

## 当前实测结论

- Ubuntu 远端已经成功装好：
  - Zig `0.15.2`
  - `cargo-zigbuild`
  - Rust `armv7-unknown-linux-gnueabihf` 目标
- `luminitor-agent` 与 `demo-plugin` 的 `armv7` 产物可以成功构建并拉回本机
- T113 上已经确认：
  - 原始 GNU 产物卡在 loader 路径
  - 修正 loader 路径后，最小 `arm-probe` 仍然 `Segmentation fault`
- 这说明当前阻塞已经从“业务代码或依赖”缩小到“交叉编译链 / ABI 兼容性”

## 当前已知风险

- `armv7-unknown-linux-gnueabihf.2.25` 这条 Zig 路线在 T113 上仍然不稳定
- 由于最小 `arm-probe` 也会段错，当前不能把问题归因到 Luminitor 业务逻辑
- 后续应优先尝试：
  - 更贴近目标板的 sysroot
  - 更明确的 `armv7` ABI / float ABI / CPU tuning
  - 或目标机本地原生工具链构建

## 推荐执行顺序

1. 先运行 `setup-armv7-cross-ubuntu.ps1`
2. 再运行 `build-armv7-via-ubuntu.ps1`
3. 先用 `arm-probe` 验证目标机是否能运行该工具链产物
4. 再把生成的 `armv7` 二进制交给 `deploy-busybox.ps1`
5. 若仍段错，优先处理 ABI / sysroot，而不是继续修改业务代码
