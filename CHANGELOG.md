# Changelog

本项目遵循 [语义化版本 2.0.0](https://semver.org/lang/zh-CN/) 与 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/) 格式。

版本号唯一来源为 `Cargo.toml` 的 `package.version`；Git 标签格式为 `vMAJOR.MINOR.PATCH`。

## [0.1.0] - 2026-12-25

首个可用版本。

### Added

- 类 Windows 11 磁贴桌面：应用分组磁贴（系统应用 / 可移动存储），单击磁贴即启动；无任务栏、无开始菜单。
- 「此电脑」窗口：命令栏（返回/前进/上一级/刷新）、面包屑地址、导航窗格、U 盘容量卡片、详情列表、文件名搜索、按名称/修改日期/类型/大小排序。
- 仅显示可移动存储（U 盘）：仅枚举 `DRIVE_REMOVABLE` 且卷信息可读的驱动器，不显示固定盘符；每 0.8 秒自动检测插拔，插入自动出现，拔出自动回到「没有 U 盘」空状态。
- 只读浏览：目录读取不跟随符号链接，不向 U 盘写入；文件通过 `ShellExecuteW` 以系统默认程序打开。
- 隐藏内容过滤：带 `FILE_ATTRIBUTE_HIDDEN` 或 `FILE_ATTRIBUTE_SYSTEM` 的文件夹与文件不显示。
- Windows Shell 真实文件图标提取（按扩展名缓存）；文件夹使用标准文件夹图标。
- Windows 11 Fluent 风格明暗主题，跟随系统 `AppsUseLightTheme`，也可在「设置」窗口或「外观」磁贴手动切换。
- 窗口管理：可拖动、右下角缩放、最大化/还原、关闭；点击磁贴重新打开。
- release 构建配置（thin LTO、单 codegen 单元、strip）与 `v0.1.0` 发布产物。
