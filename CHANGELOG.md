# Changelog

本项目遵循 [Keep a Changelog](https://keepachangelog.com/zh-CN/1.1.0/)，版本号遵循 [Semantic Versioning](https://semver.org/lang/zh-CN/)。

## [Unreleased]

## [0.3.0] - 2026-12-14

### Fixed

- 主题自动判定改为「默认深色，只有终端通过 `COLORFGBG` 明确报告浅色背景时才用浅色」，不再参考系统外观；修复深色终端下整屏被铺成白底（白屏）的问题。
- GitHub API 匿名限流（403）会让 `hurt upgrade` / `hurt doctor --check-updates` 直接失败：新增 `releases/latest` 重定向回退，产物与 `SHA256SUMS` 地址按发包命名规则拼接，不再依赖 API。

### Added

- 环境变量记忆：按 `v` 选中的环境变量文件会按工作目录写入 `config.toml` 的 `[env_memory]`，下次在该目录启动或按 `R` 刷新时自动恢复；选择「无」或文件被删除时清除对应记忆。
- TUI 内检查更新面板（默认 `U`，可自定义）：手动检查、查看更新日志、`Enter` 一键升级（下载 → SHA256 校验 → 替换当前二进制）。

## [0.2.0] - 2026-12-14

### Added

- 刷新功能升级：按 `R`（可在 `config.toml` 自定义）重读配置文件（全局目录 / 主题 / 键位 / 语言 / 排版）、重新扫描本地与全局目录树、重新加载当前 API 内容，并清理已失效的环境变量选择与执行结果；底栏新增刷新快捷键提示。刷新会保留启动时的 `--global-dir` / `--theme` 覆盖项。

### Changed

- 依赖升级：ratatui 0.29 → 0.30、crossterm 0.28 → 0.29、dirs 5 → 7、sha2 0.10 → 0.11、zip 2 → 9。
- GitHub Actions 升级：actions/checkout v7、actions/upload-artifact v7、actions/download-artifact v8、softprops/action-gh-release v3、amannn/action-semantic-pull-request v6（消除 Node.js 20 弃用告警）。

## [0.1.0] - 2026-12-10
### Added

- 双作用域工作区：自动挂载当前目录（local）与全局共享集合（global，默认 `~/.config/hurt/global`），支持作用域筛选与跨作用域复制/移动。
- 完整 API 与分组 CRUD：新建、重命名、移动、复制、删除、模糊搜索。
- Postman 风格分栏 TUI：左侧分组树 + 右上请求源码 + 右下响应检查器（Body / Headers / Asserts / Raw 四个标签）。
- 内置编辑器与外部 `$EDITOR` 两种编辑方式，外部编辑返回后自动重载。
- 多步链式请求的逐步响应查看、单面板全屏放大、HTML 验收报告一键生成并在浏览器打开。
- 6 套主题色卡（GitHub Light / Flexoki Light / Catppuccin Latte / Tokyo Night / Flexoki Dark / Catppuccin Mocha）与中英文双语界面。
- 完全可自定义的快捷键映射（写入 `config.toml`，支持热重载）。
- Agent 友好的结构化 CLI：`list` / `show` / `add` / `update` / `mv` / `cp` / `rename` / `rm` / `group` / `run` / `env` / `info` / `skill`，均支持 `--json` 与语义化退出码。
- `hurt upgrade`：基于 GitHub Releases 的新版本检测与一键自升级（SHA256 校验后替换二进制）。
- `hurt doctor`：环境自检（hurl 是否可用、配置与目录是否就绪、可选检查新版本）。
- `hurt setup`：自动识别 brew / cargo / scoop 并一键安装 hurl。
- `scripts/install.sh` 与 `scripts/install.ps1`：一键安装脚本，先探测 hurl，缺失时自动补齐，再安装 hurt。
- TUI 启动时后台静默检测新版本，顶栏提示并可通过 `hurt upgrade` 升级（可用 `check_updates = false` 或 `HURT_NO_UPDATE_CHECK=1` 关闭）。
- GitHub Actions：CI（分支命名、PR 标题、fmt、clippy、test、build）与 tag 触发的多平台发包（macOS arm64/x86_64、Linux x86_64/arm64、Windows x86_64），Release 附带更新日志与 SHA256SUMS。

[Unreleased]: https://github.com/leedalei/hurt/compare/v0.3.0...HEAD
[0.3.0]: https://github.com/leedalei/hurt/releases/tag/v0.3.0
[0.2.0]: https://github.com/leedalei/hurt/releases/tag/v0.2.0
[0.1.0]: https://github.com/leedalei/hurt/releases/tag/v0.1.0
