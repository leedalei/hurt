<div align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="./assets/logo-dark.svg" />
    <source media="(prefers-color-scheme: light)" srcset="./assets/logo.svg" />
    <img src="./assets/logo.svg" alt="hurt logo" width="380" />
  </picture>

  <p>
    <strong>A blazing-fast, free &amp; open-source Rust TUI + Agent CLI for <a href="https://hurl.dev">Hurl</a>.</strong><br/>
    Plain-text <code>.hurl</code> files for Git &amp; AI Agents — Postman-style split panes for humans.
  </p>

  <p>
    <strong>English</strong> · <a href="./README.zh-CN.md">简体中文</a>
  </p>

  <p>
    <img src="https://img.shields.io/badge/Rust-2021-orange?style=flat-square&logo=rust" alt="Rust" />
    <img src="https://img.shields.io/badge/Powered%20by-Hurl-E05260?style=flat-square" alt="Hurl" />
    <img src="https://img.shields.io/badge/License-MIT-24837B?style=flat-square" alt="MIT License" />
    <img src="https://img.shields.io/badge/Free-100%25%20Open%20Source-205EA6?style=flat-square" alt="Free & Open Source" />
    <img src="https://img.shields.io/github/actions/workflow/status/leedalei/hurt/ci.yml?style=flat-square&label=CI" alt="CI" />
    <img src="https://img.shields.io/github/v/release/leedalei/hurt?style=flat-square&label=release" alt="Latest release" />
  </p>
</div>

---

## Preview

### Light &amp; Dark Themes (6 Curated Presets)

<p align="center">
  <img src="./assets/preview-light-dark.png" alt="hurt Light and Dark theme split preview" width="100%" />
</p>

### Built-in Bilingual UI (中文 / English) &amp; Multi-Palette Support

<p align="center">
  <img src="./assets/preview-zh-en.png" alt="hurt Chinese and English split preview" width="100%" />
</p>

### Interactive Settings Panel (`s` / `Ctrl+,`)

<p align="center">
  <img src="./assets/preview-settings.png" alt="hurt Settings panel preview" width="100%" />
</p>

---

## Why `hurt`?

Modern AI Agents excel at reading, editing, and running plain-text `.hurl` files directly through `hurl` CLI — zero cloud lock-in, full Git diffability, and instant CI execution. Yet when **you** want to inspect JSON payloads, organize endpoints, tweak a header, or sign off on an acceptance run, raw terminal logs get noisy fast.

`hurt` bridges that gap with a **single ~3.7 MB native Rust binary**, instant startup, zero idle CPU usage, and a distraction-free Postman-like terminal workspace — completely **free and open source (MIT)**.

## Core Features

- **Dual-Scope Workspace (Local + Global)**: Automatically mounts both your **current working directory** and a **global shared collection** (`~/.config/hurt/global` by default). Access your personal utility APIs from anywhere, filter views (`S`), or copy/move endpoints across scopes (`P` / `m`).
- **Full API &amp; Group CRUD**: Real folders act as collapsible groups — no proprietary database. Create APIs (`n`), create groups (`N`), rename (`r`), move (`m`), duplicate (`y`), delete with confirmation (`d`), and fuzzy-search (`/`).
- **Inline &amp; External Editing**: Edit `.hurl` source directly inside the top-right pane (`e` / `i`, with `Ctrl+S` save and `Ctrl+R` save-and-run), or jump straight into your `$EDITOR` (`E`) with automatic reload upon return.
- **Postman-Style Split Layout**: Left group tree with live run status + top-right syntax-highlighted request viewer + bottom-right response inspector featuring:
  - `1:Body` — Automatic Pretty JSON syntax highlighting
  - `2:Headers` — Response headers, request headers, query params &amp; equivalent `cURL`
  - `3:Asserts` — Line-by-line `[Asserts]` pass/fail status &amp; `[Captures]` variables
  - `4:Raw` — Full verbose `hurl` diagnostic output
  - Multi-step chained request navigation (`<` / `>`) and single-pane zoom (`f`)
- **Seamless Hurl Workflow**: Switch `.env` / `.vars` variable files (`v`) — the selection is remembered per working directory — copy response body (`c`) or equivalent `cURL` (`C`), and open native Hurl HTML acceptance reports in your browser with one key (`H`).
- **6 Curated Design Palettes**: `GitHub Light`, `Flexoki Light`, `Catppuccin Latte`, `Tokyo Night`, `Flexoki Dark`, and `Catppuccin Mocha` — with full-canvas light/dark rendering and live preview via `T`.
- **Bilingual UI &amp; Visual Settings (`s`)**: Switch between **English** and **简体中文** live, tune UI density (`Compact` / `Normal` / `Comfortable`), adjust split ratios, and edit the **global directory path** inline (with `~/` expansion &amp; auto-creation) — all persisted automatically to `config.toml`.
- **Fully Customizable Keybindings**: Inspired by Vim, Lazygit, and Yazi. Remap any action in `~/.config/hurt/config.toml` (supports single keys, `ctrl`/`alt`/`shift` combos, and multi-key lists) and hot-reload via `K`.
- **Agent-First Dual-Mode CLI**: Run `hurt` with no arguments for the TUI, or use structured subcommands (`list`, `show`, `add`, `update`, `mv`, `cp`, `rename`, `rm`, `group`, `run`, `env`, `info`, `skill`) with `--json` output and semantic exit codes (`0`/`1`/`2`) — plus `hurt skill install` to teach Codex / Claude Code automatically.

## Installation

`hurt` is a front-end for the `hurl` engine, so **Hurl must be installed**. The one-line installer handles both: it detects `hurl`, installs it when missing (Homebrew / Cargo / Scoop), then installs `hurt` itself.

**macOS / Linux**

```bash
curl -fsSL https://raw.githubusercontent.com/leedalei/hurt/main/scripts/install.sh | sh
```

**Windows (PowerShell)**

```powershell
irm https://raw.githubusercontent.com/leedalei/hurt/main/scripts/install.ps1 | iex
```

Optional environment variables: `HURT_VERSION=v0.1.0`, `HURT_BIN_DIR=~/.local/bin`, `HURT_SKIP_HURL=1`, `HURT_REPO=owner/name`.

### Auto-update

```bash
hurt upgrade          # detect a new release, download, verify SHA256, replace the binary
hurt upgrade --check  # only check and print the release changelog
```

The TUI also checks for new releases silently in the background on startup and shows an indicator in the top bar. Press `U` to check on demand, read the changelog, and upgrade in place (download → SHA256 verify → replace binary). Disable the startup check with `check_updates = false` in `config.toml` or `HURT_NO_UPDATE_CHECK=1`.

### Environment check & hurl installation

```bash
hurt doctor                 # hurl / config / directories self-check
hurt doctor --check-updates # also check for a newer hurt
hurt setup                  # install hurl automatically (brew / cargo / scoop)
```

### Build from source

Requires Rust 1.75+ and [Hurl](https://hurl.dev/docs/installation.html):

```bash
git clone https://github.com/leedalei/hurt.git
cd hurt
cargo build --release

# Install to your PATH (e.g. ~/.local/bin)
mkdir -p ~/.local/bin
cp target/release/hurt ~/.local/bin/hurt.new && mv ~/.local/bin/hurt.new ~/.local/bin/hurt
```

## Quick Start

```bash
# Launch in the current directory (also mounts global collection automatically)
hurt

# Try with the bundled examples
hurt --dir ./examples

# Launch with a specific theme preset
hurt --theme tokyo-night
hurt --theme github-light

# Print active config, global directory, and resolved theme
hurt --show-paths
```

## Agent-Friendly CLI

The same `hurt` binary doubles as a structured CLI for AI Agents and scripts, sharing your local &amp; global `.hurl` collections seamlessly:

| Subcommand | Purpose |
|---|---|
| `hurt list` (`ls`) / `hurt show` (`get`) | List APIs (`--scope`, `--group`, `--search`) and read full `.hurl` source |
| `hurt add` / `hurt update` | Create or update APIs via templates, `--content`, `--file`, or `--stdin` |
| `hurt mv` / `hurt cp` / `hurt rename` / `hurt rm` | Organize APIs across groups and scopes (`local` ↔ `global`) |
| `hurt group list\|add\|rm` | Manage group directories in local or global scope |
| `hurt run` (`exec`) | Run single, multiple, grouped (`--group`), or `--all` APIs with `--env`, `-V k=v`, `--html` |
| `hurt env` / `hurt info` | Discover `.env` files, active paths, config, and `hurl` engine version |
| `hurt skill print\|install` | Output or install built-in `SKILL.md` for Codex / Claude Code |
| `hurt upgrade` (`self-update`) | Detect a new release and self-update (SHA256-verified) |
| `hurt doctor` / `hurt setup` | Environment self-check / one-command `hurl` installation |

**Exit codes** (machine-readable for Agents &amp; CI): `0` = success &amp; all assertions passed, `1` = argument / I/O error, `2` = one or more Hurl requests or assertions failed.

```bash
# Discover workspace, APIs, groups & env files
hurt info --json
hurt list --scope all --json
hurt show 01-get-echo --json
hurt env --json

# Create or update multi-line .hurl directly from stdin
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

# Organize across groups & scopes
hurt group add auth --scope global
hurt mv health --to-scope global --group auth --json
hurt cp global:auth/health --to-scope local --json
hurt rename global:auth/health health-check --json
hurt rm global:auth/health-check --json

# Run single, grouped, or all APIs with variable overrides & HTML report
hurt run health -V token=abc --env local.env --json
hurt run --group core --scope local --html /tmp/hurt-report --json

# Install built-in Agent Skill (SKILL.md) for Codex or Claude Code
hurt skill install --target codex
hurt skill install --target claude
```

## Keybindings Reference

| Category | Default Keys | Action |
|---|---|---|
| Navigation | `j` / `k`, `↑` / `↓` | Move / Scroll down &amp; up |
| Navigation | `h` / `l`, `←` / `→` | Collapse/expand group or switch focus left/right |
| Navigation | `Tab` / `Shift+Tab` | Cycle focus (Sidebar ↔ Request ↔ Response) |
| Navigation | `Ctrl+d` / `Ctrl+u`, `g` / `G` | Half-page scroll / Jump top &amp; bottom |
| Execution | `Enter` / `Ctrl+r` / `F5` | Run `.hurl` (or toggle group when on folder) |
| Execution | `v` | Select `--variables-file` (`.env` / `.vars`) |
| Execution | `1` / `2` / `3` / `4` | Switch Response tab: Body / Headers / Asserts / Raw |
| Execution | `<` / `>` | Switch step in multi-step chained requests |
| Execution | `H` | Generate &amp; open native Hurl HTML report in browser |
| Execution | `c` / `C` | Copy response body / Copy equivalent `cURL` |
| Management | `n` / `N` | New API (`.hurl`) / New group folder |
| Management | `e` / `i` | Edit source inline (`Ctrl+S` save, `Ctrl+R` save &amp; run) |
| Management | `E` | Open in external `$EDITOR` |
| Management | `r` / `m` / `y` / `P` / `d` | Rename / Move / Duplicate / Copy across scope / Delete |
| Management | `/` / `S` / `R` | Fuzzy search / Cycle scope view / Refresh (reload config, list & global info) |
| Layout &amp; System | `f` / `[` `]` / `-` `+` | Toggle zoom / Resize sidebar / Adjust vertical split |
| Layout &amp; System | `s` / `T` / `K` / `U` / `?` / `q` | Settings / Theme picker / Edit `config.toml` / Check updates / Help / Quit |

## Configuration (`~/.config/hurt/config.toml`)

Generated automatically on first launch with bilingual comments:

```toml
language = "en"              # "zh" | "en"
theme = "auto"               # "auto" (dark unless the terminal reports a light background) | "github-light" | "flexoki-light" | "catppuccin-latte" | "tokyo-night" | "flexoki-dark" | "catppuccin-mocha"
density = "normal"           # "compact" | "normal" | "comfortable"
global_dir = "~/.config/hurt/global"
hurl_bin = "hurl"
check_updates = true         # Background release check on TUI startup
# editor = "nvim"            # Defaults to $VISUAL / $EDITOR
sidebar_percent = 28
request_percent = 46

[keybindings]
run = ["enter", "ctrl+r", "f5"]
open_settings = ["s", "ctrl+,"]
toggle_theme = ["T"]

# Auto-written: last env file picked with `v`, remembered per working directory
[env_memory]
"/path/to/project" = "/path/to/project/local.env"
```

## Contributing

Contributions are very welcome! Please read [CONTRIBUTING.md](./CONTRIBUTING.md) ([简体中文](./CONTRIBUTING.zh-CN.md)) for branch naming rules, Conventional Commits, the pull request flow, and the release process. For security issues, see [SECURITY.md](./SECURITY.md) instead of opening a public issue.

## License

`hurt` is completely free and open-source software, licensed under the [MIT License](./LICENSE).
