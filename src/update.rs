//! 自动检测更新与自升级（基于 GitHub Releases）
//!
//! - check()：查询最新 Release 并与当前版本做语义化比较
//! - spawn_background_check()：TUI 启动时后台静默检查，命中新版本再通知主线程
//! - perform_self_update()：下载当前平台产物 -> SHA256 校验 -> 解压 -> 替换当前可执行文件

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// 默认仓库（可用环境变量 HURT_REPO=owner/name 覆盖，便于 fork 自建发包）
pub const DEFAULT_REPO: &str = "leedalei/hurt";

const USER_AGENT: &str = concat!("hurt/", env!("CARGO_PKG_VERSION"));

/// 解析实际使用的仓库 slug
pub fn repo_slug() -> String {
    std::env::var("HURT_REPO")
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty() && v.contains('/'))
        .unwrap_or_else(|| DEFAULT_REPO.to_string())
}

pub fn current_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseAsset {
    pub name: String,
    pub browser_download_url: String,
    #[serde(default)]
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReleaseInfo {
    pub tag_name: String,
    #[serde(default)]
    pub name: Option<String>,
    pub html_url: String,
    #[serde(default)]
    pub body: Option<String>,
    #[serde(default)]
    pub prerelease: bool,
    #[serde(default)]
    pub assets: Vec<ReleaseAsset>,
}

impl ReleaseInfo {
    pub fn version(&self) -> &str {
        self.tag_name.trim_start_matches('v')
    }

    pub fn changelog(&self) -> String {
        self.body.clone().unwrap_or_default()
    }
}

/// 当前平台对应的 Rust target triple（与发包矩阵保持一致）
pub fn target_triple() -> Result<&'static str> {
    match (std::env::consts::OS, std::env::consts::ARCH) {
        ("macos", "aarch64") => Ok("aarch64-apple-darwin"),
        ("macos", "x86_64") => Ok("x86_64-apple-darwin"),
        ("linux", "x86_64") => Ok("x86_64-unknown-linux-gnu"),
        ("linux", "aarch64") => Ok("aarch64-unknown-linux-gnu"),
        ("windows", "x86_64") => Ok("x86_64-pc-windows-msvc"),
        (os, arch) => Err(anyhow!("当前平台暂不支持自动更新：{os}-{arch}")),
    }
}

fn parse_version(raw: &str) -> Option<(u64, u64, u64, bool)> {
    let trimmed = raw.trim().trim_start_matches('v');
    let (core, prerelease) = match trimmed.split_once('-') {
        Some((core, pre)) => (core, !pre.is_empty()),
        None => (trimmed, false),
    };
    let mut nums = core.split('.');
    let major = nums.next()?.parse().ok()?;
    let minor = nums.next().unwrap_or("0").parse().ok()?;
    let patch = nums.next().unwrap_or("0").parse().ok()?;
    Some((major, minor, patch, prerelease))
}

/// latest 是否比 current 新（支持 v 前缀与预发布标识）
pub fn is_newer(latest: &str, current: &str) -> bool {
    match (parse_version(latest), parse_version(current)) {
        (Some((lm, ln, lp, lpre)), Some((cm, cn, cp, cpre))) => {
            if (lm, ln, lp) != (cm, cn, cp) {
                return (lm, ln, lp) > (cm, cn, cp);
            }
            // 同版本号：正式版新于预发布
            cpre && !lpre
        }
        _ => false,
    }
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout(timeout)
        .user_agent(USER_AGENT)
        .build()
}

fn with_auth(req: ureq::Request) -> ureq::Request {
    let token = std::env::var("HURT_GITHUB_TOKEN")
        .or_else(|_| std::env::var("GITHUB_TOKEN"))
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty());
    match token {
        Some(token) => req.set("Authorization", &format!("Bearer {token}")),
        None => req,
    }
}

/// 拉取最新 Release（GitHub API：/repos/{owner}/{repo}/releases/latest）
pub fn fetch_latest(timeout: Duration) -> Result<ReleaseInfo> {
    let url = format!(
        "https://api.github.com/repos/{}/releases/latest",
        repo_slug()
    );
    let resp = with_auth(agent(timeout).get(&url))
        .set("Accept", "application/vnd.github+json")
        .call()
        .map_err(|err| anyhow!("请求 GitHub Releases 失败：{err}"))?;
    let release: ReleaseInfo = resp.into_json().context("解析 GitHub Releases 响应失败")?;
    Ok(release)
}

#[derive(Debug, Clone, Serialize)]
pub struct UpdateStatus {
    pub current: String,
    pub latest: Option<String>,
    pub update_available: bool,
    pub release_url: Option<String>,
    pub changelog: Option<String>,
    pub error: Option<String>,
}

/// 通过 releases/latest 的 302 重定向解析最新 tag（不依赖 API，没有匿名限流）
pub fn fetch_latest_tag_via_redirect(timeout: Duration) -> Result<String> {
    let url = format!("https://github.com/{}/releases/latest", repo_slug());
    let agent = ureq::AgentBuilder::new()
        .timeout(timeout)
        .user_agent(USER_AGENT)
        .redirects(0)
        .build();
    let resp = with_auth(agent.get(&url))
        .call()
        .map_err(|err| anyhow!("请求 {url} 失败：{err}"))?;
    let location = resp.header("location").unwrap_or_default().to_string();
    let tag = location
        .rsplit("/tag/")
        .next()
        .unwrap_or_default()
        .trim()
        .to_string();
    if tag.is_empty() || tag.contains('/') {
        return Err(anyhow!("未从重定向解析到 tag（Location: {location}）"));
    }
    Ok(tag)
}

/// 不依赖 API 构造 ReleaseInfo：产物下载地址按发包命名规则拼接
pub fn release_from_tag(tag: &str) -> ReleaseInfo {
    let base = format!("https://github.com/{}/releases/download/{tag}", repo_slug());
    let mut assets = Vec::new();
    if let Ok(triple) = target_triple() {
        let ext = if cfg!(windows) { "zip" } else { "tar.gz" };
        let name = format!("hurt-{tag}-{triple}.{ext}");
        assets.push(ReleaseAsset {
            browser_download_url: format!("{base}/{name}"),
            name,
            size: 0,
        });
    }
    assets.push(ReleaseAsset {
        name: "SHA256SUMS".to_string(),
        browser_download_url: format!("{base}/SHA256SUMS"),
        size: 0,
    });
    ReleaseInfo {
        tag_name: tag.to_string(),
        name: None,
        html_url: format!("https://github.com/{}/releases/tag/{tag}", repo_slug()),
        body: None,
        prerelease: tag.contains('-'),
        assets,
    }
}

/// 获取最新 Release：优先 GitHub API；API 不可用（如 403 匿名限流）时回退到重定向解析
pub fn latest_release(timeout: Duration) -> Result<ReleaseInfo> {
    match fetch_latest(timeout) {
        Ok(release) => Ok(release),
        Err(api_err) => {
            let tag = fetch_latest_tag_via_redirect(timeout)
                .map_err(|err| anyhow!("{api_err}；回退解析也失败：{err}"))?;
            Ok(release_from_tag(&tag))
        }
    }
}

fn status_from_release(release: &ReleaseInfo, current: String) -> UpdateStatus {
    let latest = release.version().to_string();
    UpdateStatus {
        update_available: is_newer(&latest, &current),
        latest: Some(latest),
        release_url: Some(release.html_url.clone()),
        changelog: release.body.clone().filter(|b| !b.trim().is_empty()),
        current,
        error: None,
    }
}

pub fn check(timeout: Duration) -> UpdateStatus {
    let current = current_version().to_string();
    match fetch_latest(timeout) {
        Ok(release) => status_from_release(&release, current),
        Err(api_err) => match fetch_latest_tag_via_redirect(timeout) {
            Ok(tag) => {
                let release = release_from_tag(&tag);
                let mut status = status_from_release(&release, current);
                status.error = Some(format!(
                    "GitHub API 不可用（{api_err}），已回退到 releases/latest 重定向；更新日志不可用"
                ));
                status
            }
            Err(err) => UpdateStatus {
                current,
                latest: None,
                update_available: false,
                release_url: None,
                changelog: None,
                error: Some(format!("{api_err}；回退解析也失败：{err}")),
            },
        },
    }
}

#[derive(Debug, Clone)]
pub struct UpdateNotice {
    pub latest: String,
}

/// TUI 用：后台线程静默检查，命中新版本才推送通知
pub fn spawn_background_check() -> Receiver<UpdateNotice> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let status = check(Duration::from_secs(6));
        if status.update_available {
            if let Some(latest) = status.latest {
                let _ = tx.send(UpdateNotice { latest });
            }
        }
    });
    rx
}

#[derive(Debug, Clone)]
pub enum UpgradeOutcome {
    Success { version: String },
    Failed(String),
}

/// TUI 手动检查：后台返回完整状态（含更新日志与错误信息）
pub fn spawn_full_check() -> Receiver<UpdateStatus> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let _ = tx.send(check(Duration::from_secs(10)));
    });
    rx
}

/// TUI 一键升级：后台完成「检查 → 下载 → SHA256 校验 → 替换二进制」
pub fn spawn_upgrade() -> Receiver<UpgradeOutcome> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let outcome = match latest_release(Duration::from_secs(15)) {
            Ok(release) => {
                let latest = release.version().to_string();
                if !is_newer(&latest, current_version()) {
                    UpgradeOutcome::Failed(format!("当前已是最新版本 v{}", current_version()))
                } else {
                    match perform_self_update(&release) {
                        Ok(_) => UpgradeOutcome::Success { version: latest },
                        Err(err) => UpgradeOutcome::Failed(err.to_string()),
                    }
                }
            }
            Err(err) => UpgradeOutcome::Failed(err.to_string()),
        };
        let _ = tx.send(outcome);
    });
    rx
}

fn temp_dir(prefix: &str) -> Result<PathBuf> {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let dir = std::env::temp_dir().join(format!("{prefix}-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&dir).with_context(|| format!("创建临时目录失败：{}", dir.display()))?;
    Ok(dir)
}

fn pick_asset<'a>(release: &'a ReleaseInfo, triple: &str) -> Result<&'a ReleaseAsset> {
    let ext = if cfg!(windows) { ".zip" } else { ".tar.gz" };
    release
        .assets
        .iter()
        .find(|a| a.name.contains(triple) && a.name.ends_with(ext))
        .ok_or_else(|| {
            anyhow!(
                "Release {} 中未找到当前平台产物（{triple}{ext}）",
                release.tag_name
            )
        })
}

fn download(url: &str, dest: &Path, timeout: Duration) -> Result<()> {
    let resp = with_auth(agent(timeout).get(url))
        .call()
        .map_err(|err| anyhow!("下载失败：{err}"))?;
    let mut reader = resp.into_reader();
    let mut file =
        fs::File::create(dest).with_context(|| format!("创建文件失败：{}", dest.display()))?;
    std::io::copy(&mut reader, &mut file).context("写入下载内容失败")?;
    file.flush().ok();
    Ok(())
}

fn sha256_hex(path: &Path) -> Result<String> {
    use sha2::{Digest, Sha256};
    let mut file =
        fs::File::open(path).with_context(|| format!("读取文件失败：{}", path.display()))?;
    let mut hasher = Sha256::new();
    let mut buf = [0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// 用 Release 中的 SHA256SUMS 校验下载产物
fn verify_checksum(release: &ReleaseInfo, asset_name: &str, path: &Path) -> Result<()> {
    let sums = release
        .assets
        .iter()
        .find(|a| a.name == "SHA256SUMS" || a.name == "checksums.txt")
        .ok_or_else(|| anyhow!("Release 中缺少 SHA256SUMS 校验文件，拒绝替换二进制"))?;
    let resp = with_auth(agent(Duration::from_secs(30)).get(&sums.browser_download_url))
        .call()
        .map_err(|err| anyhow!("下载校验文件失败：{err}"))?;
    let text = resp.into_string().context("读取校验文件失败")?;
    let expected = text
        .lines()
        .find_map(|line| {
            let mut parts = line.split_whitespace();
            let hash = parts.next()?;
            let name = parts.next()?.trim_start_matches('*');
            if name == asset_name {
                Some(hash.to_lowercase())
            } else {
                None
            }
        })
        .ok_or_else(|| anyhow!("校验文件中未找到 {asset_name} 的哈希"))?;
    let actual = sha256_hex(path)?;
    if actual != expected {
        return Err(anyhow!("SHA256 校验失败：期望 {expected}，实际 {actual}"));
    }
    Ok(())
}

#[cfg(unix)]
fn set_executable(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms)?;
    Ok(())
}

#[cfg(windows)]
fn set_executable(_path: &Path) -> Result<()> {
    Ok(())
}

fn extract_binary(archive: &Path, work_dir: &Path) -> Result<PathBuf> {
    let bin_name = if cfg!(windows) { "hurt.exe" } else { "hurt" };
    let dest = work_dir.join(if cfg!(windows) {
        "hurt.new.exe"
    } else {
        "hurt.new"
    });

    #[cfg(unix)]
    {
        let file = fs::File::open(archive)
            .with_context(|| format!("打开压缩包失败：{}", archive.display()))?;
        let decoder = flate2::read::GzDecoder::new(file);
        let mut tar = tar::Archive::new(decoder);
        for entry in tar.entries().context("读取 tar 条目失败")? {
            let mut entry = entry?;
            let path = entry.path()?.into_owned();
            if path.file_name().map(|n| n == bin_name).unwrap_or(false) {
                entry.unpack(&dest).context("解压可执行文件失败")?;
                set_executable(&dest)?;
                return Ok(dest);
            }
        }
        Err(anyhow!("压缩包中未找到 {bin_name}"))
    }

    #[cfg(windows)]
    {
        let file = fs::File::open(archive)
            .with_context(|| format!("打开压缩包失败：{}", archive.display()))?;
        let mut zip = zip::ZipArchive::new(file).context("读取 zip 失败")?;
        for idx in 0..zip.len() {
            let mut entry = zip.by_index(idx)?;
            // zip 9.x 的 name() 返回 Result<Cow<str>, ZipError>
            let name = entry.name()?.to_string();
            if name == bin_name || name.ends_with(&format!("/{bin_name}")) {
                let mut out = fs::File::create(&dest)?;
                std::io::copy(&mut entry, &mut out)?;
                return Ok(dest);
            }
        }
        Err(anyhow!("压缩包中未找到 {bin_name}"))
    }
}

/// 下载 + 校验 + 解压 + 替换当前可执行文件，返回被替换的可执行文件路径
pub fn perform_self_update(release: &ReleaseInfo) -> Result<PathBuf> {
    let triple = target_triple()?;
    let asset = pick_asset(release, triple)?;
    let work_dir = temp_dir("hurt-update")?;
    let archive_path = work_dir.join(&asset.name);

    download(
        &asset.browser_download_url,
        &archive_path,
        Duration::from_secs(180),
    )
    .with_context(|| format!("下载 {} 失败", asset.name))?;
    verify_checksum(release, &asset.name, &archive_path)?;
    let new_bin = extract_binary(&archive_path, &work_dir)?;

    self_replace::self_replace(&new_bin).context("替换当前可执行文件失败")?;
    let current = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("hurt"));
    let _ = fs::remove_dir_all(&work_dir);
    Ok(current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions() {
        assert!(is_newer("0.2.0", "0.1.0"));
        assert!(is_newer("v1.0.0", "0.9.9"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
        assert!(is_newer("1.0.0", "1.0.0-rc.1"));
        assert!(!is_newer("1.0.0-rc.1", "1.0.0"));
        assert!(!is_newer("garbage", "0.1.0"));
    }

    #[test]
    fn target_triple_is_known() {
        // 当前开发机必然落在发包矩阵内
        assert!(target_triple().is_ok());
    }
}
