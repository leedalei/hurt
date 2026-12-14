<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./assets/logo.svg" />
    <img src="./assets/logo.svg" alt="hurt logo" width="380" />
  </picture>

  <p>
    <strong>一款极速、完全免费开源的 Rust <a href="https://hurl.dev">Hurl</a> 终端可视化（TUI）+ Agent CLI 工具。</strong><br/>
    保留纯文本 <code>.hurl</code> 对 Git 与 AI Agent 的天然友好，同时提供 Postman 式高效分栏交互。
  </p>

  <p>
    <a href="./README.md">English</a> · <strong>简体中文</strong>
  </p>

  <p>
    <img src="https://img.shields.io/badge/Rust-2021-orange?style=flat-square&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/Powered%20by-Hurl-E05260?style=flat-square" alt="Hurl" />
    <img src="https://img.shields.io/badge/License-MIT-24837B?style=flat-square" alt="MIT License" />
    <img src="https://img.shields.io/badge/免费开源-MIT-205EA6?style=flat-square" alt="免费开源" />
    <img src="https://img.shields.io/github/actions/workflow/status/leedalei/hurt/ci.yml?style=flat-square&label=CI" alt="CI" />
    <img src="https://img.shields.io/github/v/release/leedalei/hurt?style=flat-square&label=release" alt="最新版本" />
  </p>
</div>

---

## 效果预览

### Light / Dark 主题对比（内置 6 套精选设计色卡）

<p align="center">
  <img src="./assets/preview-light-dark.png" alt="hurt 浅色与深色模式斜线对比图" width="100%" />
</p>

### 原生中英双语切换 &amp; 多色卡支持

<p align="center">
  <img src="./assets/preview-zh-en.png" alt="hurt 中文与英文界面斜线对比图" width="100%" />
</p>

### 可视化设置面板（`s` / `Ctrl+,`）

<p align="center">
  <img src="./assets/preview-settings.png" alt="hurt 设置面板预览" width="100%" />
</p>

---

## 为什么做 `hurt`？

对于 AI Agent 来说，纯文本 `.hurl` 文件 + `hurl` 命令行是最顺手的接口协作形态——无云端绑定、天然进 Git、随时可回归。但在人工**查看返回 JSON、分组管理接口、快速微调参数或做结果验收**时，纯命令行日志还是不够直观。

`hurt` 用纯 Rust + Ratatui 构建：**约 3.7 MB 单二进制、毫秒级启动、空闲 0 刷屏**，让你在终端里享受类 Postman 的舒适视图，同时与原生 `hurl` CLI 及 AI Agent 共享同一份本地 `.hurl` 文件。本项目**完全免费开源（MIT 协议）**。

## 核心功能

- **当前目录 + 全局共享双作用域**：左侧自动同时挂载 `[当前目录]` 与 `[全局共享]`（默认 `~/.config/hurt/global`）。在任何目录敲 `hurt` 都能查看与执行你的常用全局接口，支持 `S` 切换作用域视图、`P` 一键跨作用域复制、`m` 任意移动分组。
- **完整 API 与分组 CRUD**：真实文件夹即分组，零私有数据库。支持新建 API（`n`）、新建分组（`N`）、重命名（`r`）、移动（`m`）、复制（`y`）、二次确认删除（`d`）以及实时模糊搜索（`/`）。
- **内置编辑 + 外部 `$EDITOR` 联动**：按 `e` / `i` 直接在右上角编辑 `.hurl`（支持中文 UTF-8、`Ctrl+S` 保存、`Ctrl+R` 保存并立即执行）；按 `E` 唤起你习惯的 `$EDITOR` 编辑完自动热重载。
- **Postman 式左右 + 上下分栏**：左侧带运行状态圆点的分组树 + 右上带行号和语法高亮的请求源码 + 右下响应详情面板：
  - `1:Body` — 自动格式化并语法高亮 Pretty JSON
  - `2:Headers` — 结构化展示响应头、请求头、Query 参数与等价 `cURL`
  - `3:Asserts` — 逐条展示 `[Asserts]` 通过/失败结果与 `[Captures]` 捕获变量
  - `4:Raw` — 完整 `hurl` 调试日志
  - 支持多步链式请求 `<` / `>` 逐条切步查看，支持 `f` 单面板全屏放大
- **与 Hurl 验收无缝衔接**：按 `v` 切换 `.env` / `.vars` 环境变量文件（选择会按工作目录自动记住，下次启动或刷新自动恢复），按 `c` 复制响应体、按 `C` 复制等价 `cURL`，按 `H` 一键生成并在浏览器打开原生 Hurl HTML 验收报告。
- **6 套内置高端设计色卡**：`GitHub Light`、`Flexoki Light`、`Catppuccin Latte`、`Tokyo Night`、`Flexoki Dark`、`Catppuccin Mocha`——整屏独立深/浅画布渲染，非编辑区极简克制，仅编辑与 JSON 区保留低饱和度语法高亮；按 `T` 可实时全屏预览并持久化。
- **中英双语 &amp; 设置面板（`s`）**：实时切换简体中文 / English，调节 3 档界面排版密度（紧凑 / 标准 / 宽松）、分栏比例，并支持在面板内直接修改**全局目录存放位置**（支持 `~/` 展开与自动创建目录），所有变更自动写入 `config.toml`。
- **全快捷键自定义**：默认吸收 Vim / Lazygit / Yazi 肌肉记忆，全部动作均可在 `~/.config/hurt/config.toml` 自定义改键（支持单键、组合键、多键列表），按 `K` 编辑后自动热重载，按 `?` 实时查看生效键位。
- **Agent 友好双模态 CLI**：无参数直接进 TUI，带子命令秒变结构化 CLI（`list` / `show` / `add` / `update` / `mv` / `cp` / `rename` / `rm` / `group` / `run` / `env` / `info` / `skill`），全支持 `--json` 与明确退出码（`0`/`1`/`2`）；执行 `hurt skill install` 即可一键安装内置 `SKILL.md` 给 Codex / Claude Code 使用。

## 安装

`hurt` 是 `hurl` 引擎的终端外壳，因此**必须先有 Hurl**。一键安装脚本会先探测 `hurl`，缺失时自动安装（Homebrew / Cargo / Scoop），然后再安装 `hurt` 本身。

**macOS / Linux**

```bash
curl -fsSL https://raw.githubusercontent.com/leedalei/hurt/main/scripts/install.sh | sh
```

**Windows（PowerShell）**

```powershell
irm https://raw.githubusercontent.com/leedalei/hurt/main/scripts/install.ps1 | iex
```

可选环境变量：`HURT_VERSION=v0.1.0`、`HURT_BIN_DIR=~/.local/bin`、`HURT_SKIP_HURL=1`、`HURT_REPO=owner/name`。

### 自动检测更新

```bash
hurt upgrade          # 检测新版本 → 下载 → SHA256 校验 → 替换当前二进制
hurt upgrade --check  # 只检测并打印更新日志
```

TUI 启动时也会在后台静默检测新版本，命中后顶栏会出现升级提示；按 `U` 可随时手动检查、查看更新日志并一键升级（下载 → SHA256 校验 → 替换二进制）。可在 `config.toml` 里设置 `check_updates = false`，或用环境变量 `HURT_NO_UPDATE_CHECK=1` 关闭启动检测。

### 环境自检与 hurl 安装

```bash
hurt doctor                 # 检查 hurl / 配置 / 目录
hurt doctor --check-updates # 同时检查 hurt 是否有新版本
hurt setup                  # 自动识别 brew / cargo / scoop 并安装 hurl
```

### 源码编译

需要 Rust 1.75+ 与 [Hurl](https://hurl.dev/docs/installation.html)：

```bash
git clone https://github.com/leedalei/hurt.git
cd hurt
cargo build --release

# 安装到 PATH（例如 ~/.local/bin）
mkdir -p ~/.local/bin
cp target/release/hurt ~/.local/bin/hurt.new && mv ~/.local/bin/hurt.new ~/.local/bin/hurt
```

## 快速开始

```bash
# 在任意目录直接启动（默认同时加载当前目录与全局目录）
hurt

# 使用自带示例目录体验
hurt --dir ./examples

# 指定色卡启动
hurt --theme tokyo-night
hurt --theme catppuccin-latte

# 查看当前配置、全局目录与生效主题
hurt --show-paths
```

## 配套 Agent CLI

同一个 `hurt` 二进制自带面向 AI Agent 与自动化脚本的结构化 CLI，与 TUI 实时共享同一份本地与全局 `.hurl` 集合：

| 子命令 | 用途 |
|---|---|
| `hurt list`（`ls`） / `hurt show`（`get`） | 拉取接口列表（支持 `--scope` / `--group` / `--search`）与查看完整 `.hurl` 源码 |
| `hurt add` / `hurt update` | 通过模板、`--content`、`--file` 或 `--stdin` 新增 / 更新 API |
| `hurt mv` / `hurt cp` / `hurt rename` / `hurt rm` | 移动、复制、重命名与删除接口（支持 `local` ↔ `global` 跨作用域） |
| `hurt group list\|add\|rm` | 列出、创建或删除本地/全局分组目录 |
| `hurt run`（`exec`） | 单接口、多接口、按分组（`--group`）或 `--all` 执行，支持 `--env`、`-V k=v`、`--html` |
| `hurt env` / `hurt info` | 发现 `.env` 变量文件、查询配置路径、全局目录与 `hurl` 版本 |
| `hurt skill print\|install` | 打印或一键安装内置 `SKILL.md` 到 Codex / Claude Code |
| `hurt upgrade`（`self-update`） | 检测新版本并一键自升级（含 SHA256 校验） |
| `hurt doctor` / `hurt setup` | 环境自检 / 一键安装 hurl |

**语义化退出码**（便于 Agent 与 CI 判断）：`0` = 执行成功且断言全通过，`1` = 参数或文件读写错误，`2` = 存在接口失败或断言未通过。

```bash
# 拉取与发现接口、分组与环境文件
hurt info --json
hurt list --scope all --json
hurt show global:基础示例/01-get-echo --json
hurt env --json

# 通过 --stdin 写入/更新多行 .hurl（避免 Shell 引号转义）
hurt add health --scope local --group core --stdin --json << 'EOF'
GET http://localhost:8080/health
HTTP 200
[Asserts]
jsonpath "$.status" == "ok"
EOF
hurt update local:core/health --stdin --json << 'EOF'
GET http://localhost:8080/health?verbose=true
HTTP 200
EOF

# 分组管理与跨作用域移动/删除
hurt group add auth --scope global
hurt mv health --to-scope global --group auth --json
hurt cp global:auth/health --to-scope local --json
hurt rename global:auth/health health-check --json
hurt rm global:auth/health-check --json

# 执行单接口 / 按分组 / 全量回归，支持变量覆盖与 HTML 验收报告
hurt run health -V token=abc --env local.env --json
hurt run --group core --scope local --html /tmp/hurt-report --json

# 一键安装内置 Agent Skill（SKILL.md）到 Codex 或 Claude Code
hurt skill install --target codex
hurt skill install --target claude
```

## 默认快捷键速查

| 分类 | 默认快捷键 | 功能说明 |
|---|---|---|
| 导航 | `j` / `k`、`↑` / `↓` | 上下移动 / 滚动 |
| 导航 | `h` / `l`、`←` / `→` | 折叠/展开分组或左右切换焦点 |
| 导航 | `Tab` / `Shift+Tab` | 轮换三面板焦点（左列表 ↔ 右上请求 ↔ 右下响应） |
| 导航 | `Ctrl+d` / `Ctrl+u`、`g` / `G` | 半页翻滚 / 跳顶跳底 |
| 执行 | `Enter` / `Ctrl+r` / `F5` | 执行当前 `.hurl`（在分组上按 Enter 折叠/展开） |
| 执行 | `v` | 切换环境变量文件（`--variables-file`） |
| 执行 | `1` / `2` / `3` / `4` | 切换响应标签：Body / Headers / Asserts / Raw |
| 执行 | `<` / `>` | 多步链式请求时逐条切换查看每步响应 |
| 执行 | `H` | 生成并在浏览器打开 Hurl 原生 HTML 验收报告 |
| 执行 | `c` / `C` | 复制响应体 / 复制等价 `cURL` 命令 |
| 管理 | `n` / `N` | 新建 API（`.hurl`）/ 新建分组目录 |
| 管理 | `e` / `i` | 内置源码编辑（`Ctrl+S` 保存，`Ctrl+R` 保存并执行） |
| 管理 | `E` | 使用外部 `$EDITOR` 打开 |
| 管理 | `r` / `m` / `y` / `P` / `d` | 重命名 / 移动分组 / 复制 / 跨作用域复制 / 删除 |
| 管理 | `/` / `S` / `R` | 模糊搜索 / 切换作用域视图 / 刷新（重载配置、列表与全局信息） |
| 布局与系统 | `f` / `[` `]` / `-` `+` | 全屏放大当前面板 / 调左右宽度 / 调上下比例 |
| 布局与系统 | `s` / `T` / `K` / `U` / `?` / `q` | 设置面板 / 选择色卡 / 编辑 `config.toml` / 检查更新 / 帮助 / 退出 |

## 自定义配置（`~/.config/hurt/config.toml`）

首次运行自动生成带中英双语注释的配置文件：

```toml
language = "zh"              # "zh" | "en"
theme = "auto"               # "auto"（默认深色，仅当终端报告浅色背景时用浅色）| "github-light" | "flexoki-light" | "catppuccin-latte" | "tokyo-night" | "flexoki-dark" | "catppuccin-mocha"
density = "normal"           # "compact" | "normal" | "comfortable"
global_dir = "~/.config/hurt/global"
hurl_bin = "hurl"
check_updates = true         # TUI 启动时后台检测新版本
# editor = "nvim"            # 留空默认读取 $VISUAL / $EDITOR
sidebar_percent = 28
request_percent = 46

[keybindings]
run = ["enter", "ctrl+r", "f5"]
open_settings = ["s", "ctrl+,"]
toggle_theme = ["T"]

# 自动写入：按 v 选中的环境变量文件，按工作目录记住
[env_memory]
"/path/to/project" = "/path/to/project/local.env"
```

## 贡献

欢迎任何形式的贡献！分支规范、提交规范（Conventional Commits）、PR 流程与发版流程请阅读 [CONTRIBUTING.zh-CN.md](./CONTRIBUTING.zh-CN.md)（[English](./CONTRIBUTING.md)）。安全问题请按 [SECURITY.md](./SECURITY.md) 私密上报，不要直接开公开 Issue。

## 开源协议

`hurt` 完全免费使用，基于 [MIT License](./LICENSE) 开源。
