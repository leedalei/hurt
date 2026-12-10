//! 环境自检（doctor）与 hurl 一键安装（setup）
//!
//! hurt 本身只是 Hurl 的 TUI/CLI 外壳，真正发请求的是 hurl 可执行文件。
//! 这里负责探测 hurl 是否可用，并在缺失时用最稳妥的包管理器补齐。

use anyhow::{anyhow, Context, Result};
use serde::Serialize;
use std::path::Path;
use std::process::Command;

use crate::update::UpdateStatus;

#[derive(Debug, Clone, Serialize)]
pub struct HurlStatus {
    pub available: bool,
    pub bin: String,
    pub path: Option<String>,
    pub version: Option<String>,
}

fn which(bin: &str) -> Option<String> {
    let locator = if cfg!(windows) { "where" } else { "which" };
    Command::new(locator)
        .arg(bin)
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map(|text| text.lines().next().unwrap_or("").trim().to_string())
        .filter(|text| !text.is_empty())
}

pub fn detect_hurl(hurl_bin: &str) -> HurlStatus {
    match Command::new(hurl_bin).arg("--version").output() {
        Ok(out) if out.status.success() => HurlStatus {
            available: true,
            bin: hurl_bin.to_string(),
            path: which(hurl_bin),
            version: String::from_utf8_lossy(&out.stdout)
                .lines()
                .next()
                .map(|line| line.trim().to_string())
                .filter(|line| !line.is_empty()),
        },
        _ => HurlStatus {
            available: false,
            bin: hurl_bin.to_string(),
            path: None,
            version: None,
        },
    }
}

/// 可自动执行的安装器（只选无需 root / 无需交互密码的方式）
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Installer {
    Brew,
    Cargo,
    Scoop,
    Manual,
}

impl Installer {
    pub fn label(self) -> &'static str {
        match self {
            Installer::Brew => "Homebrew",
            Installer::Cargo => "Cargo",
            Installer::Scoop => "Scoop",
            Installer::Manual => "手动安装",
        }
    }

    /// 返回可直接执行的 (程序, 参数)；Manual 返回 None
    pub fn command(self) -> Option<(&'static str, &'static [&'static str])> {
        match self {
            Installer::Brew => Some(("brew", &["install", "hurl"])),
            Installer::Cargo => Some(("cargo", &["install", "hurl"])),
            Installer::Scoop => Some(("scoop", &["install", "hurl"])),
            Installer::Manual => None,
        }
    }

    pub fn command_line(self) -> Option<String> {
        self.command()
            .map(|(program, args)| format!("{program} {}", args.join(" ")))
    }

    pub fn manual_hint(self) -> &'static str {
        match self {
            Installer::Manual => {
                "未找到可用的包管理器，请按官方文档安装 hurl：https://hurl.dev/docs/installation.html"
            }
            _ => "",
        }
    }
}

pub fn detect_installer() -> Installer {
    let has = |bin: &str| which(bin).is_some();

    if cfg!(target_os = "macos") && has("brew") {
        return Installer::Brew;
    }
    if cfg!(windows) {
        if has("scoop") {
            return Installer::Scoop;
        }
        if has("cargo") {
            return Installer::Cargo;
        }
        return Installer::Manual;
    }
    if has("brew") {
        return Installer::Brew;
    }
    if has("cargo") {
        return Installer::Cargo;
    }
    Installer::Manual
}

pub fn install_hurl(installer: Installer) -> Result<()> {
    let (program, args) = installer
        .command()
        .ok_or_else(|| anyhow!("{}", installer.manual_hint()))?;
    let status = Command::new(program)
        .args(args)
        .status()
        .with_context(|| format!("执行 {program} 失败"))?;
    if !status.success() {
        return Err(anyhow!(
            "{program} {} 退出码 {:?}",
            args.join(" "),
            status.code()
        ));
    }
    Ok(())
}

#[derive(Debug, Serialize)]
pub struct DoctorReport {
    pub hurt_version: String,
    pub hurl: HurlStatus,
    pub installer: Installer,
    pub install_command: Option<String>,
    pub config_path: String,
    pub config_exists: bool,
    pub global_dir: String,
    pub global_dir_writable: bool,
    pub local_dir: String,
    pub update: Option<UpdateStatus>,
    pub hints: Vec<String>,
}

pub fn build_doctor_report(
    hurl_bin: &str,
    config_path: &Path,
    global_dir: &Path,
    local_root: &Path,
    update: Option<UpdateStatus>,
) -> DoctorReport {
    let hurl = detect_hurl(hurl_bin);
    let installer = detect_installer();
    let global_dir_writable = is_writable(global_dir);

    let mut hints = Vec::new();
    if !hurl.available {
        hints.push(match installer.command_line() {
            Some(cmd) => format!("未检测到 hurl，可执行 hurt setup（将运行：{cmd}）"),
            None => format!("未检测到 hurl：{}", installer.manual_hint()),
        });
    }
    if !config_path.exists() {
        hints.push("配置文件尚未创建，首次运行时会自动生成默认配置".to_string());
    }
    if !global_dir_writable {
        hints.push(format!(
            "全局目录不可写：{}，请检查权限或修改 global_dir",
            global_dir.display()
        ));
    }
    if let Some(status) = &update {
        if status.update_available {
            hints.push(format!(
                "发现新版本 v{}，可执行 hurt upgrade 升级",
                status.latest.clone().unwrap_or_default()
            ));
        }
    }

    DoctorReport {
        hurt_version: env!("CARGO_PKG_VERSION").to_string(),
        hurl,
        installer,
        install_command: installer.command_line(),
        config_path: config_path.to_string_lossy().to_string(),
        config_exists: config_path.exists(),
        global_dir: global_dir.to_string_lossy().to_string(),
        global_dir_writable,
        local_dir: local_root.to_string_lossy().to_string(),
        update,
        hints,
    }
}

fn is_writable(dir: &Path) -> bool {
    if !dir.exists() {
        return false;
    }
    let probe = dir.join(".hurt-write-probe");
    match std::fs::write(&probe, b"") {
        Ok(()) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}
