# Contributing to hurt

English | [简体中文](./CONTRIBUTING.zh-CN.md)

Thanks for taking the time to contribute! This document covers the local dev setup, branch and commit conventions, the pull request flow, and the release process.

## 1. Local development

Requirements:

- Rust 1.75+ (`rustup` recommended)
- [Hurl](https://hurl.dev/docs/installation.html) — needed to actually run requests. Install it with `hurt setup` or `brew install hurl`.

```bash
git clone https://github.com/leedalei/hurt.git
cd hurt
cargo build
cargo test
cargo run -- --dir ./examples   # try the bundled examples
```

Before opening a PR, always run the same checks CI runs:

```bash
cargo fmt --all
cargo clippy --all-targets -- -D warnings
cargo test --all-targets
```

## 2. Branch naming

`main` is protected: never push to it directly. Always work on a branch named `<type>/<kebab-case-description>` (lowercase, no spaces):

| Prefix | Use for |
| --- | --- |
| `feat/` | new user-facing feature |
| `fix/` | bug fix |
| `docs/` | documentation only |
| `refactor/` | internal restructuring, no behavior change |
| `perf/` | performance improvement |
| `test/` | tests only |
| `build/` | dependencies, packaging |
| `ci/` | workflows and automation |
| `chore/` | maintenance chores |
| `revert/` | revert of a previous change |
| `release/` | release preparation, e.g. `release/0.2.0` |
| `hotfix/` | urgent fix on top of the last release |

Examples: `feat/self-update`, `fix/sidebar-scroll-overflow`, `docs/contributing-guide`.

CI enforces this pattern on pull requests.

## 3. Commit messages (Conventional Commits)

Format: `<type>(<optional scope>): <imperative summary>`

```
feat(update): add background release check on startup
fix(runner): keep stderr when hurl exits with code 2
docs(readme): document one-line installer
```

- Allowed types: `feat`, `fix`, `docs`, `style`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `revert`.
- Keep the summary under 72 characters, in the imperative mood.
- Breaking changes: add `!` after the type (`feat(cli)!: ...`) and explain in the body.
- Reference issues with `Closes #123` / `Refs #123` in the body or footer.

## 4. Pull requests

1. Fork the repository and create your branch from `main`.
2. Keep the PR focused — one logical change per PR. Split unrelated refactors.
3. Fill in the PR template: motivation, approach, how you verified it.
4. Make sure CI is green (branch name, PR title, fmt, clippy, test, build).
5. Update docs (`README.md` / `README.zh-CN.md`, `CHANGELOG.md` under `Unreleased`) when behavior changes.
6. A maintainer reviews and merges with **squash merge**; the PR title becomes the commit message, so it must follow Conventional Commits.

## 5. Release process

Releases are fully automated from tags:

1. Move the entries under `## [Unreleased]` in `CHANGELOG.md` into a new `## [X.Y.Z] - YYYY-MM-DD` section, and bump `version` in `Cargo.toml`.
2. Open a `release/X.Y.Z` PR and merge it into `main`.
3. Tag and push:

   ```bash
   git tag vX.Y.Z
   git push origin vX.Y.Z
   ```

4. The `Release` workflow builds all platforms (macOS arm64/x86_64, Linux x86_64/arm64, Windows x86_64), packages tar.gz/zip archives with `SHA256SUMS`, and publishes a GitHub Release whose body is taken from the matching `CHANGELOG.md` section (falling back to GitHub-generated notes).
5. Users upgrade with `hurt upgrade` or the one-line installer.

Versioning: SemVer. Patch for fixes, minor for backwards-compatible features, major for breaking CLI/TUI changes.

## 6. Code style and structure

- Format with `cargo fmt` (default rustfmt config); CI fails on unformatted code.
- No clippy warnings: `cargo clippy --all-targets -- -D warnings`.
- Keep modules focused:

  | File | Responsibility |
  | --- | --- |
  | `src/main.rs` | CLI entry, terminal setup, event loop |
  | `src/app.rs` | TUI state and key handling |
  | `src/ui.rs` | rendering |
  | `src/config.rs` | config file, keymap, actions |
  | `src/workspace.rs` | local/global tree scanning and CRUD |
  | `src/runner.rs` | invoking `hurl` and parsing reports |
  | `src/update.rs` | release check and self-update |
  | `src/setup.rs` | environment doctor and hurl installation |

- User-facing strings in the TUI should go through `src/i18n.rs` (`t(lang, zh, en)`).
- New TUI actions must be registered in `Action` (`key_name`, `label_in`, `group_in`, `all`) and given a default binding in `default_keybinding_map`.

## 7. Reporting bugs and requesting features

Use the issue templates. For security issues, see [SECURITY.md](./SECURITY.md) — do not open a public issue.
