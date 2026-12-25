# usb-launcher

U 盘场景的类 Windows 磁贴桌面系统（MVP）。启动后直接展示分组应用磁贴桌面，仅识别可移动存储（U 盘），文件浏览全程只读，不向 U 盘写入任何数据。

## 功能

- **磁贴桌面**：应用按分组以磁贴呈现，**单击磁贴即启动**；无任务栏、无开始菜单。
  - 「系统应用」：此电脑（大磁贴）、设置、外观（一键切换明暗）、退出。
  - 「可移动存储」：每个 U 盘一张大磁贴（卷标、盘符、已用/总容量），单击打开；未插入 U 盘时显示「没有 U 盘」提示磁贴。
- **只显示 U 盘**：不再枚举 C/D 等固定盘符；自动识别插入/拔出（每 0.8 秒检测），插入即出现、拔出自动回到「没有 U 盘」。
- **此电脑窗口**：Win11 风格命令栏、面包屑、导航窗格、设备容量卡片与详情列表；支持返回/前进/上一级/刷新、文件名搜索、按名称/修改日期/类型/大小排序。
- **只读浏览**：目录与元数据读取不跟随符号链接，不向 U 盘写入；文件以系统默认程序打开（`ShellExecuteW`）。
- **隐藏内容过滤**：带隐藏或系统属性（`FILE_ATTRIBUTE_HIDDEN` / `FILE_ATTRIBUTE_SYSTEM`）的文件夹和文件不显示，如 `System Volume Information`、`$RECYCLE.BIN`。
- **外观**：Windows 11 Fluent 风格语义色，明暗主题跟随系统（`AppsUseLightTheme`），也可在「设置」窗口或「外观」磁贴手动切换。
- **窗口管理**：窗口可拖动、缩放、最大化/还原、关闭，点击对应磁贴重新打开。

## 运行环境

- Windows 10 / 11（x86_64）
- 开发构建需要 Rust 稳定版工具链（本项目验证版本：rustc 1.101.0，`x86_64-pc-windows-msvc`）

## 构建

```powershell
cargo build --release
# 产物：target\release\usb-launcher.exe
```

### 项目内隔离环境（可选）

仓库内 `.env\` 是可选的本地自包含环境（Rust 工具链、Cargo 缓存、编译产物、临时目录与 gh 配置），已被 `.gitignore` 排除，不随仓库分发。若本机已有该目录，可用：

```powershell
. .\.env\activate.ps1   # 设置 CARGO_HOME / RUSTUP_HOME / CARGO_TARGET_DIR / TEMP 到 .env 内
cargo run               # 或 cargo build --release
```

## 项目结构

```
src/
  main.rs       程序入口与窗口选项
  app.rs        应用状态、U 盘轮询与主题轮询
  desktop.rs    磁贴桌面：分组磁贴、窗口框架、设置窗口
  explorer.rs   「此电脑」窗口：U 盘卡片、导航、文件列表
  fs_util.rs    U 盘枚举、只读目录扫描、格式化、Shell 打开
  icons.rs      线性 UI 图标与 Windows Shell 文件图标提取
  theme.rs      Windows 11 Fluent 风格明暗主题
Cargo.toml      依赖与 release 构建配置
Cargo.lock      锁定依赖版本
```

## 安全说明

- 仅枚举 `DRIVE_REMOVABLE` 类型的可移动磁盘；无介质或无法读取卷信息的驱动器不显示。
- 不提供任何写入、删除、重命名或格式化 U 盘的操作。
- 隐藏或系统属性的文件夹/文件不会进入列表。

## 版本管理

- 版本号遵循 [语义化版本 2.0.0](https://semver.org/lang/zh-CN/)：`MAJOR.MINOR.PATCH`。`0.y.z` 为初始开发阶段：`MINOR` 递增表示新增或变更功能（可能含不兼容调整），`PATCH` 递增表示缺陷修复。
- 唯一版本来源：`Cargo.toml` 的 `package.version`，发布时与 `CHANGELOG.md` 同步更新。
- Git 标签：`vMAJOR.MINOR.PATCH`（annotated tag，如 `v0.1.0`），与 GitHub Release 及其中附带的 `usb-launcher-vX.Y.Z-windows-x64.exe` 一致。
- 变更记录见 [CHANGELOG.md](CHANGELOG.md)。

## Roadmap

- 桌面磁贴扫描并启动 U 盘内的便携应用（`TileAction::PortableApp` 已预留）。
- 清理编译警告，文件修改日期本地化显示。

## License

[MIT](LICENSE)
