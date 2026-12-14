# lockkeyrust

> 在 Windows 上锁定笔记本内置键盘，保留外接键盘与触摸板 —— 一个常驻系统托盘的小工具。

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

lockkeyrust 通过 Windows PnP 接口临时移除内置键盘设备，使其立即停止输入，而 USB / 蓝牙外接键盘和触摸板完全不受影响。适合把笔记本当作主机、外接键盘使用，或临时需要"禁用内置键盘"的场景。解锁时重新扫描设备即可恢复，无需重启。

本项目使用 **Rust** 编写，只依赖 Win32 API，编译产物为单个自包含的 `.exe`，无需 .NET 或额外运行库。

## 特性

- **托盘常驻**：右下角图标，左键单击切换锁定 / 解锁，右键菜单提供完整操作。
- **真实校验**：锁定后重新枚举设备并短暂轮询，只有内置键盘确实失效才报告成功，杜绝"假成功"。
- **外接键盘保护**：锁定前检测是否存在可用外接键盘，若没有则弹窗确认，防止锁死后无法输入。
- **自动解锁**：默认锁定 10 分钟后自动恢复，可配置时长或关闭。
- **全局热键**：默认 `Ctrl+Alt+K` 一键切换，支持自定义。
- **开机自启**：通过计划任务（登录时 + 最高权限）实现，重启后自动恢复锁定状态。
- **退出保护**：锁定状态下退出会提示先解锁，避免留下无键盘的机器。
- **单实例**：重复启动不会产生多个托盘图标。
- **内置诊断**：附带的命令行工具可查看所有键盘设备的判定详情。

## 工作原理

Windows 笔记本的内置键盘通常有两种接入方式：

1. **PS/2 / ACPI 键盘**（如 `ACPI\PNP0303`）：可通过 PnP 禁用。
2. **内部 USB 复合设备**（部分品牌，如 ITE 控制器）：PnP 禁用会被固件拒绝，`ConfigFlags` 注册表修改也会被系统重置。

lockkeyrust 的锁定策略按优先级尝试：

- 对内部 USB 复合设备，调用 `pnputil /remove-device <实例ID>` **立即移除**；
- 对其他节点回退到 SetupAPI 的 `DIF_PROPERTYCHANGE` **PnP 禁用**；
- 解锁时调用 `pnputil /scan-devices` 让被移除的设备重新枚举。

设备"是否为内置"的判定综合了：显式登记的实例 ID、位置路径中的主板内嵌标记（如 `ITEK`）、硬件 ID 前缀、位置信息，以及 ACPI 总线兜底；USB / 蓝牙设备默认不视为内置，避免误伤外接键盘。

> 移除设备在重启后会重新出现，因此"持久锁定"依赖托盘开机自启，在登录时按配置重新执行锁定。

## 下载与使用

1. 从 Releases 下载 `lockkeyrust-tray.exe`（或自行编译，见下文）。
2. 双击运行。程序需要管理员权限，非管理员启动时会自动弹出 UAC 提权。
3. 右下角出现托盘图标后：
   - **左键单击**：切换锁定 / 解锁；
   - **右键菜单**：锁定内置键盘 / 解锁内置键盘 / 查看状态 / 开机自动启动 / 打开配置文件 / 退出；
   - **全局热键** `Ctrl+Alt+K`：切换锁定 / 解锁。

锁定成功后，内置键盘立即失效；解锁后系统会重新识别内置键盘（通常几秒内）。

## 配置

配置文件位于 `%APPDATA%\lockkeyrust\config.json`，首次通过托盘"打开配置文件"会自动生成。示例：

```json
{
  "internalDeviceInstanceIds": [],
  "internalHardwareIdPrefixes": [
    "ACPI\\PNP0303",
    "ACPI\\VEN_",
    "HID\\VID_06CB",
    "HID\\VID_17EF",
    "HID\\VID_04F3",
    "USB\\VID_048D&PID_C982",
    "HID\\VID_048D&PID_C982"
  ],
  "requireExternalKeyboard": true,
  "autoUnlockTimeoutMinutes": 10,
  "globalHotkey": "Ctrl+Alt+K",
  "persistentLock": false,
  "locked": false
}
```

| 字段 | 说明 |
| --- | --- |
| `internalDeviceInstanceIds` | 手动指定视为内置键盘的设备实例 ID（优先级最高） |
| `internalHardwareIdPrefixes` | 识别内置键盘的硬件 ID 前缀；启动时会自动补齐新增的默认项 |
| `requireExternalKeyboard` | 锁定前是否必须检测到外接键盘 |
| `autoUnlockTimeoutMinutes` | 自动解锁分钟数；`0` 表示不自动解锁 |
| `persistentLock` | 为 `true` 时重启后保持锁定 |
| `globalHotkey` | 全局热键，支持 `Ctrl`/`Alt`/`Shift`/`Win` + 字母/数字/`F1`-`F12` |
| `locked` | 程序维护的锁定状态记录，请勿手动修改 |

### 内置键盘识别不准怎么办？

在托盘"查看状态"或命令行 `debug` 中确认目标设备的实例 ID / 硬件 ID，然后：

- 把完整实例 ID 加入 `internalDeviceInstanceIds`；或
- 把硬件 ID 前缀加入 `internalHardwareIdPrefixes`。

## 命令行（诊断）

除托盘外，工程还提供命令行二进制用于诊断与脚本调用：

```bash
lockkeyrust status        # 查看当前锁定状态
lockkeyrust debug         # 列出所有键盘设备、总线、内置判定与位置路径
lockkeyrust lock          # 锁定内置键盘（需管理员）
lockkeyrust lock --force  # 跳过外接键盘检查强制锁定
lockkeyrust unlock        # 解锁（需管理员）
```

退出码：`0` 成功；`2` 缺少外接键盘；`4` 需要管理员；`5` 设备操作失败；`7` 需要重启。

## 从源码构建

需要 [Rust](https://rustup.rs/) 工具链。Windows 上推荐 GNU 目标（自带 MinGW 链接器，无需安装 Visual Studio）：

```bash
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

产物位于 `target/x86_64-pc-windows-gnu/release/`：

- `lockkeyrust-tray.exe` —— 托盘程序（窗口子系统，无控制台）
- `lockkeyrust.exe` —— 命令行诊断工具

> 本项目使用 GNU 工具链时，`cfgmgr32` 的导入库可能缺失，因此代码在运行时从 `cfgmgr32.dll` 动态解析相关函数，无需额外链接配置。

## 项目结构

```
src/
  lib.rs         # 库入口，导出各模块
  main.rs        # 命令行入口
  tray_main.rs   # 托盘入口（窗口子系统，自动提权）
  tray.rs        # 托盘图标、菜单、热键、自动解锁、开机自启、退出保护
  core.rs        # 锁定/解锁核心逻辑与结果校验
  devices.rs     # 键盘枚举、总线归类与内置判定
  config.rs      # 配置读写
  win32.rs       # 最小 Win32 FFI 声明（含 cfgmgr32 动态加载）
  cli.rs         # 命令行子命令实现
```

## 安全与恢复

- 锁定 / 解锁设备需要管理员权限。
- **恢复方式**：托盘右键"解锁内置键盘"；或运行 `lockkeyrust unlock`（管理员）；或重启后由托盘按配置处理。
- 若担心锁死后无法输入，请保持"外接键盘保护"开启（默认开启），并确保身边有可用外接键盘或触摸板。
- 本工具只移除键盘设备，不修改系统文件、不动文件关联、不写入自启动注册表项（开机自启使用计划任务，可在托盘菜单一键关闭）。

## 已知限制

- 仅支持 Windows 10 / 11。
- 不同品牌内置键盘的硬件标识不同，可能需要按上文补充配置才能准确识别。
- "持久锁定"依赖托盘在登录时运行；若禁用托盘开机自启，重启后不会自动锁定。

## 许可证

[MIT](LICENSE)

## 贡献

欢迎提交 Issue 和 Pull Request。提交前请确保 `cargo build --release` 无警告，并在真实设备上验证锁定 / 解锁闭环。
