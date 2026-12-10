# 贡献指南

[English](./CONTRIBUTING.md) | 简体中文

感谢你愿意为 hurt 出一份力！本文覆盖本地开发环境、分支与提交规范、PR 流程以及发版流程。

## 1. 本地开发

环境要求：

- Rust 1.75+（推荐用 `rustup` 管理）
- [Hurl](https://hurl.dev/docs/installation.html)：真正发请求靠它，可以执行 `hurt setup` 或 `brew install hurl` 安装

```bash
git clone https://github.com/leedalei/hurt.git
cd hurt
cargo build
cargo test
cargo run -- --dir ./examples   # 用自带示例试跑
```

提 PR 之前，请先跑一遍与 CI 完全一致的检查：

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## 2. 分支规范

`main` 是受保护分支，禁止直接推送。所有改动都在 `<type>/<kebab-case 描述>` 分支上完成（全小写、不含空格）：

| 前缀 | 用途 |
| --- | --- |
| `feat/` | 新增用户可见功能 |
| `fix/` | 缺陷修复 |
| `docs/` | 仅文档 |
| `refactor/` | 内部重构，行为不变 |
| `perf/` | 性能优化 |
| `test/` | 仅测试 |
| `build/` | 依赖与打包 |
| `ci/` | 工作流与自动化 |
| `chore/` | 杂项维护 |
| `revert/` | 回滚某次改动 |
| `release/` | 发版准备，如 `release/0.2.0` |
| `hotfix/` | 基于最近一次发布的紧急修复 |

示例：`feat/self-update`、`fix/sidebar-scroll-overflow`、`docs/contributing-guide`。

CI 会校验 PR 的分支名，不符合规范会直接失败。

## 3. 提交规范（Conventional Commits）

格式：`<type>(<可选 scope>): <祈使句摘要>`

```
feat(update): 启动时后台检测新版本
fix(runner): hurl 以退出码 2 结束时保留 stderr
docs(readme): 补充一键安装脚本说明
```

- type 取值：`feat`、`fix`、`docs`、`style`、`refactor`、`perf`、`test`、`build`、`ci`、`chore`、`revert`。
- 摘要控制在 72 字符以内，使用祈使语气。
- 破坏性变更：在 type 后加 `!`（如 `feat(cli)!: ...`），并在正文说明影响。
- 关联 Issue：正文或脚注写 `Closes #123` / `Refs #123`。

## 4. Pull Request 流程

1. Fork 仓库，从 `main` 切出你的分支。
2. 一个 PR 只做一件事，夹带的无关重构请拆开。
3. 按模板填写：动机、做法、你如何验证。
4. 确保 CI 全绿（分支名、PR 标题、fmt、clippy、test、build）。
5. 行为有变化时同步更新文档（`README.md` / `README.zh-CN.md`，以及 `CHANGELOG.md` 的 `Unreleased` 段落）。
6. 维护者评审后以 **Squash merge** 合入，PR 标题会成为最终 commit message，因此必须符合 Conventional Commits。

## 5. 发版流程

发版由 tag 全自动完成：

1. 把 `CHANGELOG.md` 中 `## [Unreleased]` 的内容整理成 `## [X.Y.Z] - YYYY-MM-DD` 段落，并同步修改 `Cargo.toml` 的 `version`。
2. 提交 `release/X.Y.Z` 分支的 PR 并合入 `main`。
3. 打 tag 并推送：

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

4. `Release` 工作流自动构建全平台产物（macOS arm64/x86_64、Linux x86_64/arm64、Windows x86_64），打包 tar.gz / zip 并生成 `SHA256SUMS`，然后创建 GitHub Release；更新日志优先取 `CHANGELOG.md` 对应版本段落，取不到时回退为 GitHub 自动生成的 notes。
5. 用户通过 `hurt upgrade` 或一键安装脚本升级。

版本号遵循 SemVer：修复升 patch，向后兼容的新功能升 minor，破坏性变更升 major。

## 6. 代码风格与目录结构

- 用 `cargo fmt` 格式化（默认 rustfmt 配置），CI 会拒绝未格式化代码。
- 不允许 clippy 警告：`cargo clippy --all-targets -- -D warnings`。
- 模块职责保持单一：

  | 文件 | 职责 |
  | --- | --- |
  | `src/main.rs` | CLI 入口、终端初始化、事件循环 |
  | `src/app.rs` | TUI 状态与按键处理 |
  | `src/ui.rs` | 渲染 |
  | `src/config.rs` | 配置文件、键位映射、动作定义 |
  | `src/workspace.rs` | 本地/全局目录树扫描与 CRUD |
  | `src/runner.rs` | 调用 hurl 并解析报告 |
  | `src/update.rs` | 版本检测与自升级 |
  | `src/setup.rs` | 环境自检与 hurl 安装 |

- TUI 中面向用户的文案统一走 `src/i18n.rs` 的 `t(lang, zh, en)`。
- 新增 TUI 动作需在 `Action` 中补齐 `key_name` / `label_in` / `group_in` / `all`，并在 `default_keybinding_map` 里给出默认键位。

## 7. 缺陷与需求反馈

请使用 Issue 模板。安全问题请看 [SECURITY.md](./SECURITY.md)，不要直接开公开 Issue。
