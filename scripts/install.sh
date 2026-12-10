#!/usr/bin/env sh
# hurt 一键安装脚本 / one-line installer
#
# 用法 / Usage:
#   curl -fsSL https://raw.githubusercontent.com/leedalei/hurt/main/scripts/install.sh | sh
#
# 可选环境变量 / Optional env:
#   HURT_REPO=owner/name      指定仓库（fork 自建时使用）
#   HURT_VERSION=v0.1.0       指定版本（默认 latest）
#   HURT_BIN_DIR=~/.local/bin 安装目录
#   HURT_SKIP_HURL=1          跳过 hurl 检测与自动安装

set -eu

REPO="${HURT_REPO:-leedalei/hurt}"
REQUESTED_TAG="${HURT_VERSION:-}"
BIN_DIR="${HURT_BIN_DIR:-$HOME/.local/bin}"
SKIP_HURL="${HURT_SKIP_HURL:-0}"

info() { printf '==> %s\n' "$1"; }
warn() { printf '警告: %s\n' "$1" >&2; }
fail() { printf '错误: %s\n' "$1" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1; }

# ---------- 1. 平台探测 ----------
OS="$(uname -s)"
ARCH="$(uname -m)"
case "$OS" in
  Darwin) OS_KEY="macos" ;;
  Linux) OS_KEY="linux" ;;
  *) fail "暂不支持的操作系统: $OS（Windows 请使用 scripts/install.ps1）" ;;
esac
case "$ARCH" in
  arm64 | aarch64) ARCH_KEY="aarch64" ;;
  x86_64 | amd64) ARCH_KEY="x86_64" ;;
  *) fail "暂不支持的架构: $ARCH" ;;
esac
if [ "$OS_KEY" = "macos" ]; then
  TARGET="${ARCH_KEY}-apple-darwin"
else
  TARGET="${ARCH_KEY}-unknown-linux-gnu"
fi

# ---------- 2. 确保 hurl 可用 ----------
ensure_hurl() {
  if need hurl; then
    info "已检测到 hurl: $(hurl --version 2>/dev/null | head -n 1)"
    return 0
  fi

  info "未检测到 hurl（hurt 依赖它执行请求），尝试自动安装"
  if need brew; then
    info "使用 Homebrew 安装 hurl"
    brew install hurl || { warn "brew install hurl 失败"; return 1; }
  elif need cargo; then
    info "使用 Cargo 安装 hurl（首次编译较慢）"
    cargo install hurl || { warn "cargo install hurl 失败"; return 1; }
  else
    warn "未找到 brew / cargo，请手动安装 hurl: https://hurl.dev/docs/installation.html"
    return 1
  fi

  if need hurl; then
    info "hurl 安装完成: $(hurl --version 2>/dev/null | head -n 1)"
    return 0
  fi
  warn "hurl 安装后仍不可用，请检查 PATH"
  return 1
}

# ---------- 3. 解析要安装的版本 ----------
resolve_tag() {
  if [ -n "$REQUESTED_TAG" ]; then
    printf '%s' "$REQUESTED_TAG"
    return 0
  fi

  json="$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" 2>/dev/null || true)"
  tag="$(printf '%s' "$json" | grep -m1 '"tag_name"' | cut -d '"' -f 4)"
  if [ -z "$tag" ]; then
    loc="$(curl -fsSLI "https://github.com/$REPO/releases/latest" 2>/dev/null | tr -d '\r' | grep -i '^location:' | tail -n 1)"
    tag="${loc##*/tag/}"
  fi
  [ -n "$tag" ] || fail "无法解析最新版本，请确认 $REPO 已发布 Release，或用 HURT_VERSION 指定版本"
  printf '%s' "$tag"
}

# ---------- 4. 下载 + 校验 + 安装 ----------
main() {
  if [ "$SKIP_HURL" = "1" ]; then
    info "已跳过 hurl 检测（HURT_SKIP_HURL=1）"
  else
    ensure_hurl || warn "继续安装 hurt，但缺少 hurl 时无法执行请求"
  fi

  need curl || fail "需要 curl"
  need tar || fail "需要 tar"

  tag="$(resolve_tag)"
  asset="hurt-${tag}-${TARGET}.tar.gz"
  base="https://github.com/$REPO/releases/download/$tag"
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT

  info "下载 $asset"
  curl -fL --progress-bar -o "$tmp/$asset" "$base/$asset" || fail "下载失败: $base/$asset"

  if curl -fsSL -o "$tmp/SHA256SUMS" "$base/SHA256SUMS"; then
    expected="$(awk -v n="$asset" '$2 == n || $2 == "*" n { print $1; exit }' "$tmp/SHA256SUMS")"
    if [ -n "$expected" ]; then
      if need sha256sum; then
        actual="$(sha256sum "$tmp/$asset" | awk '{print $1}')"
      elif need shasum; then
        actual="$(shasum -a 256 "$tmp/$asset" | awk '{print $1}')"
      else
        actual=""
        warn "未找到 sha256sum / shasum，跳过校验"
      fi
      if [ -n "$actual" ]; then
        [ "$actual" = "$expected" ] || fail "SHA256 校验失败，已中止安装"
        info "SHA256 校验通过"
      fi
    fi
  else
    warn "未找到 SHA256SUMS，跳过校验"
  fi

  tar -xzf "$tmp/$asset" -C "$tmp" || fail "解压失败"
  bin="$(find "$tmp" -type f -name hurt | head -n 1)"
  [ -n "$bin" ] || fail "压缩包中未找到 hurt 可执行文件"

  mkdir -p "$BIN_DIR"
  install -m 0755 "$bin" "$BIN_DIR/hurt.new"
  mv "$BIN_DIR/hurt.new" "$BIN_DIR/hurt"
  info "已安装 hurt $tag -> $BIN_DIR/hurt"

  case ":$PATH:" in
    *":$BIN_DIR:"*) ;;
    *) warn "$BIN_DIR 不在 PATH 中，请先把它加入 PATH" ;;
  esac

  info "完成！运行 hurt 启动 TUI，运行 hurt doctor 检查环境"
}

main "$@"
