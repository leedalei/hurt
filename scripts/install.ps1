# hurt 一键安装脚本 (Windows / PowerShell)
#
# 用法 / Usage:
#   irm https://raw.githubusercontent.com/leedalei/hurt/main/scripts/install.ps1 | iex
#
# 可选环境变量: HURT_REPO / HURT_VERSION / HURT_BIN_DIR / HURT_SKIP_HURL

$ErrorActionPreference = "Stop"

$Repo = if ($env:HURT_REPO) { $env:HURT_REPO } else { "leedalei/hurt" }
$Tag = $env:HURT_VERSION
$BinDir = if ($env:HURT_BIN_DIR) { $env:HURT_BIN_DIR } else { Join-Path $env:LOCALAPPDATA "hurt\bin" }
$SkipHurl = $env:HURT_SKIP_HURL -eq "1"

function Info($msg) { Write-Host "==> $msg" -ForegroundColor Cyan }
function Warn($msg) { Write-Host "警告: $msg" -ForegroundColor Yellow }

# ---------- 1. 确保 hurl 可用 ----------
if ($SkipHurl) {
    Info "已跳过 hurl 检测（HURT_SKIP_HURL=1）"
}
elseif (Get-Command hurl -ErrorAction SilentlyContinue) {
    Info "已检测到 hurl: $((hurl --version) | Select-Object -First 1)"
}
else {
    Info "未检测到 hurl（hurt 依赖它执行请求），尝试自动安装"
    if (Get-Command scoop -ErrorAction SilentlyContinue) {
        scoop install hurl
    }
    elseif (Get-Command cargo -ErrorAction SilentlyContinue) {
        cargo install hurl
    }
    else {
        Warn "未找到 scoop / cargo，请手动安装 hurl: https://hurl.dev/docs/installation.html"
    }
}

# ---------- 2. 解析版本 ----------
if (-not $Tag) {
    $rel = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "hurt-installer" }
    $Tag = $rel.tag_name
}
$target = "x86_64-pc-windows-msvc"
$asset = "hurt-$Tag-$target.zip"
$base = "https://github.com/$Repo/releases/download/$Tag"

$tmp = Join-Path ([System.IO.Path]::GetTempPath()) ("hurt-install-" + [guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmp -Force | Out-Null

try {
    Info "下载 $asset"
    Invoke-WebRequest -Uri "$base/$asset" -OutFile (Join-Path $tmp $asset)

    try {
        $sums = (Invoke-WebRequest -Uri "$base/SHA256SUMS").Content
        $line = ($sums -split "`n") | Where-Object { $_ -like "*$asset*" } | Select-Object -First 1
        if ($line) {
            $expected = ($line -split "\s+")[0].ToLower()
            $actual = (Get-FileHash (Join-Path $tmp $asset) -Algorithm SHA256).Hash.ToLower()
            if ($expected -ne $actual) { throw "SHA256 校验失败，已中止安装" }
            Info "SHA256 校验通过"
        }
    }
    catch {
        Warn "跳过校验: $_"
    }

    Expand-Archive -Path (Join-Path $tmp $asset) -DestinationPath $tmp -Force
    $bin = Get-ChildItem -Path $tmp -Recurse -Filter "hurt.exe" | Select-Object -First 1
    if (-not $bin) { throw "压缩包中未找到 hurt.exe" }

    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    Copy-Item $bin.FullName (Join-Path $BinDir "hurt.exe") -Force
    Info "已安装 hurt $Tag -> $BinDir\hurt.exe"

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($userPath -notlike "*$BinDir*") {
        [Environment]::SetEnvironmentVariable("Path", "$userPath;$BinDir", "User")
        Info "已把 $BinDir 加入用户 PATH（重新打开终端生效）"
    }

    Info "完成！运行 hurt 启动 TUI，运行 hurt doctor 检查环境"
}
finally {
    Remove-Item -Recurse -Force $tmp -ErrorAction SilentlyContinue
}
