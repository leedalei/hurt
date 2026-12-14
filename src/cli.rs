use crate::config::AppConfig;
use crate::runner::{execute_hurl_with_options, RunResult};
use crate::setup;
use crate::update;
use crate::workspace::{
    build_tree, copy_api_to_dir, create_api, create_group, delete_entry, list_env_options,
    list_group_options, move_api_to_dir, parse_hurl_summary, rename_entry, Scope, ScopeFilter,
    TreeNodeKind,
};
use anyhow::{anyhow, Context, Result};
use clap::{Args, Subcommand, ValueEnum};
use serde::Serialize;
use std::collections::HashSet;
use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum ScopeArg {
    All,
    Local,
    Global,
}

impl From<ScopeArg> for ScopeFilter {
    fn from(value: ScopeArg) -> Self {
        match value {
            ScopeArg::All => ScopeFilter::All,
            ScopeArg::Local => ScopeFilter::LocalOnly,
            ScopeArg::Global => ScopeFilter::GlobalOnly,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum WriteScopeArg {
    Local,
    Global,
}

impl From<WriteScopeArg> for Scope {
    fn from(value: WriteScopeArg) -> Self {
        match value {
            WriteScopeArg::Local => Scope::Local,
            WriteScopeArg::Global => Scope::Global,
        }
    }
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum SkillTargetArg {
    Codex,
    Claude,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 列出当前目录与全局目录下的所有 .hurl API
    #[command(alias = "ls")]
    List(ListArgs),

    /// 查看指定 API 的完整 .hurl 源码与元信息
    #[command(alias = "get")]
    Show(ShowArgs),

    /// 新建一个 .hurl API（支持模板或 --content / --stdin 直接写入）
    #[command(aliases = ["new", "create"])]
    Add(AddArgs),

    /// 更新已有 .hurl API 内容（支持 --content / --file / --stdin）
    #[command(aliases = ["edit", "set"])]
    Update(UpdateArgs),

    /// 移动 API 到其他分组或跨作用域（local <-> global）
    Mv(MoveArgs),

    /// 复制 API 到同目录、指定分组或另一作用域
    Cp(CopyArgs),

    /// 重命名 API 或分组
    Rename(RenameArgs),

    /// 删除 API 或分组
    #[command(alias = "delete")]
    Rm(RemoveArgs),

    /// 管理分组目录（list / add / rm）
    Group {
        #[command(subcommand)]
        action: GroupAction,
    },

    /// 执行一个或多个 .hurl API（支持按分组/全量执行、变量覆盖、HTML 报告与 --json 结构化输出）
    #[command(alias = "exec")]
    Run(RunArgs),

    /// 列出可用的环境变量文件（.env / .vars）
    Env {
        /// 以 JSON 格式输出
        #[arg(long)]
        json: bool,
    },

    /// 查看配置路径、工作目录、全局目录与 hurl 状态
    Info {
        /// 以 JSON 格式输出
        #[arg(long)]
        json: bool,
    },

    /// 输出或一键安装给 AI Agent 使用的 hurt Skill（SKILL.md）
    Skill {
        #[command(subcommand)]
        action: SkillAction,
    },

    /// 检测新版本并一键升级 hurt（基于 GitHub Releases）
    #[command(alias = "self-update")]
    Upgrade(UpgradeArgs),

    /// 环境自检：hurl 是否可用、配置与目录是否就绪、可选检查新版本
    #[command(alias = "check")]
    Doctor(DoctorArgs),

    /// 一键安装 hurl（自动识别 brew / cargo / scoop）
    Setup(SetupArgs),
}

#[derive(Args, Debug)]
pub struct ListArgs {
    /// 作用域筛选：all / local / global
    #[arg(short = 's', long = "scope", value_enum, default_value_t = ScopeArg::All)]
    pub scope: ScopeArg,
    /// 按分组路径前缀筛选（如 users 或 基础示例）
    #[arg(long = "group")]
    pub group: Option<String>,
    /// 关键字模糊过滤（匹配名称、路径、方法或 URL）
    #[arg(short = 'q', long = "search")]
    pub search: Option<String>,
    /// 输出结构化 JSON（推荐给 AI Agent 使用）
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct ShowArgs {
    /// 目标 API（支持名称、相对路径、绝对路径，或 local:/global: 前缀）
    pub target: String,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct AddArgs {
    /// API 名称（自动补全 .hurl 后缀）
    pub name: String,
    /// 目标作用域：local（默认）或 global
    #[arg(short = 's', long = "scope", value_enum, default_value_t = WriteScopeArg::Local)]
    pub scope: WriteScopeArg,
    /// 目标分组目录（可为多级路径，如 users/auth，不存在会自动创建）
    #[arg(long = "group")]
    pub group: Option<String>,
    /// 模板 HTTP 方法（未提供 --content/--stdin/--file 时生效）
    #[arg(short = 'X', long = "method", default_value = "GET")]
    pub method: String,
    /// 模板目标 URL（未提供 --content/--stdin/--file 时生效）
    #[arg(
        short = 'u',
        long = "url",
        default_value = "http://localhost:8080/api/example"
    )]
    pub url: String,
    /// 直接写入完整 .hurl 内容
    #[arg(long = "content")]
    pub content: Option<String>,
    /// 从指定文件读取内容写入
    #[arg(short = 'f', long = "file")]
    pub file: Option<PathBuf>,
    /// 从标准输入读取完整 .hurl 内容（适合 Agent 多行写入）
    #[arg(long = "stdin")]
    pub stdin: bool,
    /// 若同名文件已存在则覆盖
    #[arg(long = "force")]
    pub force: bool,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct UpdateArgs {
    /// 目标 API（名称、路径或 local:/global: 前缀）
    pub target: String,
    /// 新的完整 .hurl 内容
    #[arg(long = "content")]
    pub content: Option<String>,
    /// 从文件读取新内容
    #[arg(short = 'f', long = "file")]
    pub file: Option<PathBuf>,
    /// 从标准输入读取新内容
    #[arg(long = "stdin")]
    pub stdin: bool,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct MoveArgs {
    /// 源 API（名称、路径或 local:/global: 前缀）
    pub target: String,
    /// 目标分组路径（留空或 "." 表示目标作用域根目录）
    #[arg(long = "group")]
    pub group: Option<String>,
    /// 目标作用域（不传则保持原作用域）
    #[arg(long = "to-scope", value_enum)]
    pub to_scope: Option<WriteScopeArg>,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct CopyArgs {
    /// 源 API
    pub target: String,
    /// 目标分组路径（不传则复制到目标作用域根目录或原目录）
    #[arg(long = "group")]
    pub group: Option<String>,
    /// 目标作用域（不传则保持原作用域）
    #[arg(long = "to-scope", value_enum)]
    pub to_scope: Option<WriteScopeArg>,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct RenameArgs {
    /// 源 API 名称或路径
    pub target: String,
    /// 新名称
    pub new_name: String,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct RemoveArgs {
    /// 目标 API 或分组
    pub target: String,
    /// 删除分组目录及其内全部内容
    #[arg(short = 'r', long = "recursive")]
    pub recursive: bool,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Subcommand, Debug)]
pub enum GroupAction {
    /// 列出所有分组
    #[command(alias = "ls")]
    List {
        #[arg(long)]
        json: bool,
    },
    /// 新建分组目录
    Add {
        /// 分组名称（支持多级路径如 users/auth）
        name: String,
        #[arg(short = 's', long = "scope", value_enum, default_value_t = WriteScopeArg::Local)]
        scope: WriteScopeArg,
        #[arg(long)]
        json: bool,
    },
    /// 删除分组目录
    #[command(alias = "delete")]
    Rm {
        /// 分组路径（相对所选作用域）
        name: String,
        #[arg(short = 's', long = "scope", value_enum, default_value_t = WriteScopeArg::Local)]
        scope: WriteScopeArg,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args, Debug)]
pub struct RunArgs {
    /// 要执行的一个或多个 API（名称、路径或 local:/global: 前缀）
    pub targets: Vec<String>,
    /// 执行指定作用域下的所有 API
    #[arg(long = "all")]
    pub all: bool,
    /// 按分组路径批量执行
    #[arg(long = "group")]
    pub group: Option<String>,
    /// 配合 --all 或 --group 使用的作用域：all / local / global
    #[arg(short = 's', long = "scope", value_enum, default_value_t = ScopeArg::All)]
    pub scope: ScopeArg,
    /// 指定环境变量文件（支持文件名模糊匹配或路径，传给 hurl --variables-file）
    #[arg(short = 'e', long = "env")]
    pub env: Option<String>,
    /// 动态注入/覆盖变量，可重复传入（格式 key=value，传给 hurl --variable）
    #[arg(short = 'V', long = "var")]
    pub vars: Vec<String>,
    /// 生成原生 Hurl HTML 验收报告到指定目录
    #[arg(long = "html")]
    pub html: Option<PathBuf>,
    /// 输出结构化 JSON（推荐给 AI Agent 使用）
    #[arg(long)]
    pub json: bool,
}

#[derive(Subcommand, Debug)]
pub enum SkillAction {
    /// 打印内置 Agent SKILL.md 内容
    Print,
    /// 一键安装 hurt Skill 到本机 Agent 技能目录（默认 ~/.codex/skills/hurt/SKILL.md）
    Install {
        /// 目标 Agent 类型：codex（默认）或 claude
        #[arg(long = "target", value_enum, default_value_t = SkillTargetArg::Codex)]
        target: SkillTargetArg,
        /// 自定义安装目录（覆盖 --target）
        #[arg(long = "dir")]
        dir: Option<PathBuf>,
        /// 输出结构化 JSON
        #[arg(long)]
        json: bool,
    },
}

#[derive(Args, Debug)]
pub struct UpgradeArgs {
    /// 仅检测新版本并输出更新日志，不执行升级
    #[arg(long = "check")]
    pub check: bool,
    /// 跳过确认直接升级
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Args, Debug)]
pub struct DoctorArgs {
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
    /// 同时检查 hurt 是否有新版本
    #[arg(long = "check-updates")]
    pub check_updates: bool,
}

#[derive(Args, Debug)]
pub struct SetupArgs {
    /// 只打印将要执行的安装命令，不实际执行
    #[arg(long = "print")]
    pub print: bool,
    /// 跳过确认直接安装
    #[arg(short = 'y', long = "yes")]
    pub yes: bool,
    /// 输出结构化 JSON
    #[arg(long)]
    pub json: bool,
}

#[derive(Debug, Clone, Serialize)]
struct ApiSummaryJson {
    id: String,
    scope: String,
    group: String,
    name: String,
    method: String,
    url: String,
    path: String,
}

#[derive(Debug, Serialize)]
struct RunBatchJson {
    ok: bool,
    total: usize,
    passed: usize,
    failed: usize,
    html_report: Option<String>,
    results: Vec<RunItemJson>,
}

#[derive(Debug, Serialize)]
struct RunItemJson {
    id: String,
    scope: String,
    name: String,
    #[serde(flatten)]
    result: RunResult,
}

/// 返回进程退出码：0=成功，2=接口执行/断言未通过，Err=参数或系统错误（主函数转退出码 1）
pub fn execute_command(config: &AppConfig, local_root: &Path, command: Commands) -> Result<i32> {
    match command {
        Commands::List(args) => cmd_list(config, local_root, args),
        Commands::Show(args) => cmd_show(config, local_root, args),
        Commands::Add(args) => cmd_add(config, local_root, args),
        Commands::Update(args) => cmd_update(config, local_root, args),
        Commands::Mv(args) => cmd_move(config, local_root, args),
        Commands::Cp(args) => cmd_copy(config, local_root, args),
        Commands::Rename(args) => cmd_rename(config, local_root, args),
        Commands::Rm(args) => cmd_remove(config, local_root, args),
        Commands::Group { action } => cmd_group(config, local_root, action),
        Commands::Run(args) => cmd_run(config, local_root, args),
        Commands::Env { json } => cmd_env(config, local_root, json),
        Commands::Info { json } => cmd_info(config, local_root, json),
        Commands::Skill { action } => cmd_skill(action),
        Commands::Upgrade(args) => cmd_upgrade(args),
        Commands::Doctor(args) => cmd_doctor(config, local_root, args),
        Commands::Setup(args) => cmd_setup(args),
    }
}

fn collect_apis(
    config: &AppConfig,
    local_root: &Path,
    scope_filter: ScopeFilter,
    group_filter: Option<&str>,
    search: &str,
) -> Vec<ApiSummaryJson> {
    let collapsed = HashSet::new();
    let nodes = build_tree(
        local_root,
        &config.global_dir,
        scope_filter,
        &collapsed,
        search,
    );
    let mut out = Vec::new();
    for node in nodes {
        if let TreeNodeKind::Api { method, url } = node.kind {
            let root = match node.scope {
                Scope::Local => local_root,
                Scope::Global => &config.global_dir,
            };
            let rel = node
                .path
                .strip_prefix(root)
                .unwrap_or(&node.path)
                .to_path_buf();
            let group = rel
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            if let Some(gf) = group_filter {
                let gf_norm = gf.trim_matches('/');
                if !gf_norm.is_empty()
                    && group != gf_norm
                    && !group.starts_with(&format!("{gf_norm}/"))
                {
                    continue;
                }
            }
            let scope_str = match node.scope {
                Scope::Local => "local",
                Scope::Global => "global",
            };
            let rel_no_ext = rel
                .to_string_lossy()
                .strip_suffix(".hurl")
                .unwrap_or(&rel.to_string_lossy())
                .to_string();
            out.push(ApiSummaryJson {
                id: format!("{scope_str}:{rel_no_ext}"),
                scope: scope_str.to_string(),
                group,
                name: node.name,
                method,
                url,
                path: node.path.to_string_lossy().to_string(),
            });
        }
    }
    out
}

fn resolve_api(config: &AppConfig, local_root: &Path, target: &str) -> Result<ApiSummaryJson> {
    let trimmed = target.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("目标 API 不能为空"));
    }

    // 1. Direct path check
    let candidate_path = PathBuf::from(trimmed);
    let direct_path = if candidate_path.is_file() {
        Some(candidate_path.canonicalize().unwrap_or(candidate_path))
    } else if !trimmed.ends_with(".hurl") {
        let with_ext = PathBuf::from(format!("{trimmed}.hurl"));
        if with_ext.is_file() {
            Some(with_ext.canonicalize().unwrap_or(with_ext))
        } else {
            None
        }
    } else {
        None
    };

    if let Some(path) = direct_path {
        let (scope, root) = if path.starts_with(&config.global_dir) {
            ("global", config.global_dir.as_path())
        } else {
            ("local", local_root)
        };
        let rel = path.strip_prefix(root).unwrap_or(&path);
        let rel_str = rel.to_string_lossy();
        let rel_no_ext = rel_str.strip_suffix(".hurl").unwrap_or(&rel_str);
        let group = rel
            .parent()
            .map(|p| p.to_string_lossy().to_string())
            .unwrap_or_default();
        let name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("api")
            .to_string();
        let (method, url) = parse_hurl_summary(&path);
        return Ok(ApiSummaryJson {
            id: format!("{scope}:{rel_no_ext}"),
            scope: scope.to_string(),
            group,
            name,
            method,
            url,
            path: path.to_string_lossy().to_string(),
        });
    }

    // 2. Scope prefix + ID / relative path / name matching
    let (scope_filter, query) = if let Some(rest) = trimmed.strip_prefix("local:") {
        (ScopeFilter::LocalOnly, rest.trim())
    } else if let Some(rest) = trimmed.strip_prefix("global:") {
        (ScopeFilter::GlobalOnly, rest.trim())
    } else {
        (ScopeFilter::All, trimmed)
    };
    let query_no_ext = query.strip_suffix(".hurl").unwrap_or(query);

    let all = collect_apis(config, local_root, scope_filter, None, "");

    // Exact id or exact relative path match
    let exact: Vec<_> = all
        .iter()
        .filter(|item| {
            let rel_id = item.id.split_once(':').map(|(_, r)| r).unwrap_or(&item.id);
            item.id.eq_ignore_ascii_case(trimmed) || rel_id.eq_ignore_ascii_case(query_no_ext)
        })
        .cloned()
        .collect();
    if exact.len() == 1 {
        return Ok(exact.into_iter().next().unwrap());
    }
    if exact.len() > 1 {
        let choices = exact
            .iter()
            .map(|a| a.id.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(anyhow!(
            "目标 `{target}` 匹配到多个 API，请带作用域前缀明确指定: {choices}"
        ));
    }

    // Exact filename (stem) match
    let by_name: Vec<_> = all
        .iter()
        .filter(|item| item.name.eq_ignore_ascii_case(query_no_ext))
        .cloned()
        .collect();
    if by_name.len() == 1 {
        return Ok(by_name.into_iter().next().unwrap());
    }
    if by_name.len() > 1 {
        let choices = by_name
            .iter()
            .map(|a| a.id.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(anyhow!(
            "目标 `{target}` 存在同名 API，请用完整 ID 指定: {choices}"
        ));
    }

    // Substring fallback if unique
    let lower = query_no_ext.to_ascii_lowercase();
    let fuzzy: Vec<_> = all
        .iter()
        .filter(|item| item.id.to_ascii_lowercase().contains(&lower))
        .cloned()
        .collect();
    if fuzzy.len() == 1 {
        return Ok(fuzzy.into_iter().next().unwrap());
    }
    if fuzzy.len() > 1 {
        let choices = fuzzy
            .iter()
            .map(|a| a.id.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(anyhow!(
            "目标 `{target}` 模糊匹配到多个 API，请明确指定: {choices}"
        ));
    }

    Err(anyhow!(
        "未找到匹配的 API `{target}`（可用 `hurt list --json` 查看全部可用 ID）"
    ))
}

fn resolve_env_file(config: &AppConfig, local_root: &Path, raw: &str) -> Result<PathBuf> {
    let direct = PathBuf::from(raw);
    if direct.is_file() {
        return Ok(direct.canonicalize().unwrap_or(direct));
    }
    let envs = list_env_options(local_root, &config.global_dir);
    let lower = raw.to_ascii_lowercase();
    let matches: Vec<_> = envs
        .into_iter()
        .filter(|e| {
            e.label.to_ascii_lowercase().contains(&lower)
                || e.path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_ascii_lowercase() == lower)
                    .unwrap_or(false)
        })
        .collect();
    if matches.len() == 1 {
        return Ok(matches.into_iter().next().unwrap().path);
    }
    if matches.len() > 1 {
        let labels = matches
            .iter()
            .map(|e| e.label.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        return Err(anyhow!("环境变量文件 `{raw}` 匹配到多项: {labels}"));
    }
    Err(anyhow!(
        "未找到环境变量文件 `{raw}`（可用 `hurt env --json` 查看可用文件）"
    ))
}

fn scope_root(config: &AppConfig, local_root: &Path, scope: Scope) -> PathBuf {
    match scope {
        Scope::Local => local_root.to_path_buf(),
        Scope::Global => config.global_dir.clone(),
    }
}

fn read_content_override(
    content: Option<String>,
    file: Option<PathBuf>,
    use_stdin: bool,
) -> Result<Option<String>> {
    if let Some(text) = content {
        return Ok(Some(text));
    }
    if let Some(path) = file {
        let text = fs::read_to_string(&path)
            .with_context(|| format!("读取源文件失败: {}", path.display()))?;
        return Ok(Some(text));
    }
    if use_stdin {
        let mut buf = String::new();
        io::stdin().read_to_string(&mut buf)?;
        return Ok(Some(buf));
    }
    Ok(None)
}

fn cmd_list(config: &AppConfig, local_root: &Path, args: ListArgs) -> Result<i32> {
    let items = collect_apis(
        config,
        local_root,
        args.scope.into(),
        args.group.as_deref(),
        args.search.as_deref().unwrap_or(""),
    );
    if args.json {
        println!("{}", serde_json::to_string_pretty(&items)?);
    } else if items.is_empty() {
        println!("(未找到 .hurl API)");
    } else {
        for item in &items {
            println!("{:<36} {:<6} {}", item.id, item.method, item.url);
        }
    }
    Ok(0)
}

fn cmd_show(config: &AppConfig, local_root: &Path, args: ShowArgs) -> Result<i32> {
    let api = resolve_api(config, local_root, &args.target)?;
    let content =
        fs::read_to_string(&api.path).with_context(|| format!("读取文件失败: {}", api.path))?;
    if args.json {
        let out = serde_json::json!({
            "id": api.id,
            "scope": api.scope,
            "group": api.group,
            "name": api.name,
            "method": api.method,
            "url": api.url,
            "path": api.path,
            "content": content,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        print!("{content}");
        if !content.ends_with('\n') {
            println!();
        }
    }
    Ok(0)
}

fn cmd_add(config: &AppConfig, local_root: &Path, args: AddArgs) -> Result<i32> {
    let scope: Scope = args.scope.into();
    let mut target_dir = scope_root(config, local_root, scope);
    if let Some(grp) = &args.group {
        let clean_grp = grp.trim_matches('/');
        if !clean_grp.is_empty() {
            target_dir = target_dir.join(clean_grp);
        }
    }

    let custom_content = read_content_override(args.content, args.file, args.stdin)?;
    let file_name = if args.name.ends_with(".hurl") {
        args.name.clone()
    } else {
        format!("{}.hurl", args.name)
    };
    let dest_path = target_dir.join(&file_name);

    let created = if let Some(text) = custom_content {
        fs::create_dir_all(&target_dir)?;
        if dest_path.exists() && !args.force {
            return Err(anyhow!(
                "目标文件已存在: {}（加 --force 可覆盖，或用 `hurt update` 更新）",
                dest_path.display()
            ));
        }
        fs::write(&dest_path, text)?;
        dest_path
    } else {
        if dest_path.exists() && args.force {
            fs::remove_file(&dest_path)?;
        }
        create_api(&target_dir, &args.name, &args.method, &args.url)?
    };

    let resolved = resolve_api(config, local_root, &created.to_string_lossy())?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&resolved)?);
    } else {
        println!("已创建: {} ({})", resolved.id, resolved.path);
    }
    Ok(0)
}

fn cmd_update(config: &AppConfig, local_root: &Path, args: UpdateArgs) -> Result<i32> {
    let api = resolve_api(config, local_root, &args.target)?;
    let new_content = read_content_override(args.content, args.file, args.stdin)?
        .ok_or_else(|| anyhow!("请通过 --content、--file 或 --stdin 提供更新内容"))?;
    fs::write(&api.path, &new_content).with_context(|| format!("写入文件失败: {}", api.path))?;
    let updated = resolve_api(config, local_root, &api.path)?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&updated)?);
    } else {
        println!("已更新: {} ({})", updated.id, updated.path);
    }
    Ok(0)
}

fn cmd_move(config: &AppConfig, local_root: &Path, args: MoveArgs) -> Result<i32> {
    let api = resolve_api(config, local_root, &args.target)?;
    let orig_scope = if api.scope == "global" {
        Scope::Global
    } else {
        Scope::Local
    };
    let dest_scope = args.to_scope.map(Scope::from).unwrap_or(orig_scope);
    let mut dest_dir = scope_root(config, local_root, dest_scope);
    if let Some(grp) = &args.group {
        let clean = grp.trim_matches('/');
        if !clean.is_empty() && clean != "." {
            dest_dir = dest_dir.join(clean);
        }
    }
    let moved = move_api_to_dir(Path::new(&api.path), &dest_dir)?;
    let resolved = resolve_api(config, local_root, &moved.to_string_lossy())?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&resolved)?);
    } else {
        println!("已移动: {} -> {}", api.id, resolved.id);
    }
    Ok(0)
}

fn cmd_copy(config: &AppConfig, local_root: &Path, args: CopyArgs) -> Result<i32> {
    let api = resolve_api(config, local_root, &args.target)?;
    let orig_scope = if api.scope == "global" {
        Scope::Global
    } else {
        Scope::Local
    };
    let dest_scope = args.to_scope.map(Scope::from).unwrap_or(orig_scope);
    let mut dest_dir = if args.to_scope.is_none() && args.group.is_none() {
        Path::new(&api.path)
            .parent()
            .map(Path::to_path_buf)
            .unwrap_or_else(|| scope_root(config, local_root, dest_scope))
    } else {
        scope_root(config, local_root, dest_scope)
    };
    if let Some(grp) = &args.group {
        let clean = grp.trim_matches('/');
        if !clean.is_empty() && clean != "." {
            dest_dir = dest_dir.join(clean);
        }
    }
    let copied = copy_api_to_dir(Path::new(&api.path), &dest_dir)?;
    let resolved = resolve_api(config, local_root, &copied.to_string_lossy())?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&resolved)?);
    } else {
        println!("已复制: {} -> {}", api.id, resolved.id);
    }
    Ok(0)
}

fn cmd_rename(config: &AppConfig, local_root: &Path, args: RenameArgs) -> Result<i32> {
    let api = resolve_api(config, local_root, &args.target)?;
    let renamed = rename_entry(Path::new(&api.path), &args.new_name, true)?;
    let resolved = resolve_api(config, local_root, &renamed.to_string_lossy())?;
    if args.json {
        println!("{}", serde_json::to_string_pretty(&resolved)?);
    } else {
        println!("已重命名: {} -> {}", api.id, resolved.id);
    }
    Ok(0)
}

fn cmd_remove(config: &AppConfig, local_root: &Path, args: RemoveArgs) -> Result<i32> {
    if let Ok(api) = resolve_api(config, local_root, &args.target) {
        delete_entry(Path::new(&api.path), false)?;
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "deleted": api.id,
                    "path": api.path,
                    "type": "api"
                }))?
            );
        } else {
            println!("已删除 API: {}", api.id);
        }
        return Ok(0);
    }

    // Check if target refers to a group directory
    let (scope, rel) = if let Some(r) = args.target.strip_prefix("global:") {
        (Scope::Global, r)
    } else if let Some(r) = args.target.strip_prefix("local:") {
        (Scope::Local, r)
    } else {
        (Scope::Local, args.target.as_str())
    };
    let dir_path = scope_root(config, local_root, scope).join(rel.trim_matches('/'));
    if dir_path.is_dir() {
        let non_empty = fs::read_dir(&dir_path)?.next().is_some();
        if non_empty && !args.recursive {
            return Err(anyhow!(
                "分组 `{}` 非空，请加 `--recursive` 确认删除",
                dir_path.display()
            ));
        }
        delete_entry(&dir_path, true)?;
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "deleted": args.target,
                    "path": dir_path.to_string_lossy(),
                    "type": "group"
                }))?
            );
        } else {
            println!("已删除分组: {}", dir_path.display());
        }
        return Ok(0);
    }

    Err(anyhow!("未找到目标 API 或分组 `{}`", args.target))
}

fn cmd_group(config: &AppConfig, local_root: &Path, action: GroupAction) -> Result<i32> {
    match action {
        GroupAction::List { json } => {
            let groups = list_group_options(local_root, &config.global_dir);
            if json {
                let payload: Vec<_> = groups
                    .iter()
                    .map(|g| {
                        serde_json::json!({
                            "label": g.label,
                            "path": g.path.to_string_lossy(),
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&payload)?);
            } else {
                for g in groups {
                    println!("{:<32} {}", g.label, g.path.display());
                }
            }
            Ok(0)
        }
        GroupAction::Add { name, scope, json } => {
            let root = scope_root(config, local_root, scope.into());
            let clean = name.trim_matches('/');
            let created = if clean.contains('/') {
                let full = root.join(clean);
                fs::create_dir_all(&full)?;
                full
            } else {
                create_group(&root, clean)?
            };
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "created": clean,
                        "path": created.to_string_lossy(),
                    }))?
                );
            } else {
                println!("已创建分组: {}", created.display());
            }
            Ok(0)
        }
        GroupAction::Rm { name, scope, json } => {
            let root = scope_root(config, local_root, scope.into());
            let path = root.join(name.trim_matches('/'));
            if !path.is_dir() {
                return Err(anyhow!("分组不存在: {}", path.display()));
            }
            delete_entry(&path, true)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "deleted": name,
                        "path": path.to_string_lossy(),
                    }))?
                );
            } else {
                println!("已删除分组: {}", path.display());
            }
            Ok(0)
        }
    }
}

fn cmd_run(config: &AppConfig, local_root: &Path, args: RunArgs) -> Result<i32> {
    let env_path = match &args.env {
        Some(raw) => Some(resolve_env_file(config, local_root, raw)?),
        None => None,
    };

    let mut apis = Vec::new();
    if args.all || args.group.is_some() {
        apis = collect_apis(
            config,
            local_root,
            args.scope.into(),
            args.group.as_deref(),
            "",
        );
    } else if !args.targets.is_empty() {
        for target in &args.targets {
            apis.push(resolve_api(config, local_root, target)?);
        }
    } else {
        return Err(anyhow!(
            "请指定要执行的 API（如 `hurt run 01-get-echo`），或传入 `--group <分组>` / `--all`"
        ));
    }

    if apis.is_empty() {
        return Err(anyhow!("未匹配到任何可执行的 .hurl API"));
    }

    let mut results = Vec::new();
    let mut passed = 0usize;
    let mut failed = 0usize;

    for api in apis {
        let run = execute_hurl_with_options(
            &config.hurl_bin,
            Path::new(&api.path),
            env_path.as_deref(),
            &args.vars,
            args.html.as_deref(),
        );
        if run.success {
            passed += 1;
        } else {
            failed += 1;
        }
        results.push(RunItemJson {
            id: api.id,
            scope: api.scope,
            name: api.name,
            result: run,
        });
    }

    let html_report = args
        .html
        .as_ref()
        .map(|d| d.join("index.html").to_string_lossy().to_string());

    if args.json {
        let batch = RunBatchJson {
            ok: failed == 0,
            total: results.len(),
            passed,
            failed,
            html_report,
            results,
        };
        println!("{}", serde_json::to_string_pretty(&batch)?);
    } else {
        for item in &results {
            let icon = if item.result.success { "PASS" } else { "FAIL" };
            let status = item
                .result
                .entries
                .last()
                .and_then(|e| e.status)
                .map(|s| format!("HTTP {s}"))
                .unwrap_or_else(|| format!("exit {}", item.result.exit_code));
            println!(
                "[{icon}] {:<34} {:<10} {}ms",
                item.id, status, item.result.total_time_ms
            );
            if let Some(entry) = item.result.entries.last() {
                if !entry.response_body_pretty.is_empty() && results.len() == 1 {
                    println!("{}", entry.response_body_pretty);
                }
            }
            if !item.result.success {
                if let Some(err) = &item.result.error_summary {
                    eprintln!("       {err}");
                }
            }
        }
        if let Some(rep) = html_report {
            println!("HTML 报告: {rep}");
        }
        println!(
            "汇总: {} 通过 / {} 失败 (共 {})",
            passed,
            failed,
            results.len()
        );
    }

    Ok(if failed == 0 { 0 } else { 2 })
}

fn cmd_env(config: &AppConfig, local_root: &Path, json: bool) -> Result<i32> {
    let envs = list_env_options(local_root, &config.global_dir);
    if json {
        let payload: Vec<_> = envs
            .iter()
            .map(|e| {
                serde_json::json!({
                    "label": e.label,
                    "path": e.path.to_string_lossy(),
                })
            })
            .collect();
        println!("{}", serde_json::to_string_pretty(&payload)?);
    } else if envs.is_empty() {
        println!("(未找到 .env / .vars 环境变量文件)");
    } else {
        for e in envs {
            println!("{:<32} {}", e.label, e.path.display());
        }
    }
    Ok(0)
}

fn cmd_info(config: &AppConfig, local_root: &Path, json: bool) -> Result<i32> {
    let hurl_version = Command::new(&config.hurl_bin)
        .arg("--version")
        .output()
        .ok()
        .and_then(|o| {
            if o.status.success() {
                Some(
                    String::from_utf8_lossy(&o.stdout)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .trim()
                        .to_string(),
                )
            } else {
                None
            }
        });

    if json {
        let out = serde_json::json!({
            "hurt_version": env!("CARGO_PKG_VERSION"),
            "config_path": config.config_path.to_string_lossy(),
            "global_dir": config.global_dir.to_string_lossy(),
            "local_dir": local_root.to_string_lossy(),
            "language": config.language.config_value(),
            "theme": config.theme.resolve().label(),
            "density": config.density.config_value(),
            "hurl_bin": config.hurl_bin,
            "hurl_version": hurl_version,
        });
        println!("{}", serde_json::to_string_pretty(&out)?);
    } else {
        println!("hurt 版本: {}", env!("CARGO_PKG_VERSION"));
        println!("配置文件: {}", config.config_path.display());
        println!("全局目录: {}", config.global_dir.display());
        println!("当前目录: {}", local_root.display());
        println!("主题色卡: {}", config.theme.resolve().label());
        println!(
            "Hurl 引擎: {}",
            hurl_version.as_deref().unwrap_or("未检测到 hurl")
        );
    }
    Ok(0)
}

fn cmd_skill(action: SkillAction) -> Result<i32> {
    match action {
        SkillAction::Print => {
            print!("{HURT_SKILL_MD}");
            Ok(0)
        }
        SkillAction::Install { target, dir, json } => {
            let install_dir = if let Some(custom) = dir {
                custom
            } else {
                let home = dirs::home_dir().ok_or_else(|| anyhow!("无法获取用户主目录"))?;
                match target {
                    SkillTargetArg::Codex => home.join(".codex").join("skills").join("hurt"),
                    SkillTargetArg::Claude => home.join(".claude").join("skills").join("hurt"),
                }
            };
            fs::create_dir_all(&install_dir)?;
            let skill_path = install_dir.join("SKILL.md");
            fs::write(&skill_path, HURT_SKILL_MD)?;
            if json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "installed": true,
                        "path": skill_path.to_string_lossy(),
                    }))?
                );
            } else {
                println!("已安装 hurt Agent Skill: {}", skill_path.display());
            }
            Ok(0)
        }
    }
}

fn confirm(prompt: &str) -> Result<bool> {
    use std::io::Write;
    print!("{prompt} [y/N] ");
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(matches!(input.trim().to_lowercase().as_str(), "y" | "yes"))
}

fn cmd_upgrade(args: UpgradeArgs) -> Result<i32> {
    let release = match update::latest_release(Duration::from_secs(15)) {
        Ok(release) => release,
        Err(err) => {
            if args.json {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&serde_json::json!({
                        "ok": false,
                        "error": err.to_string(),
                    }))?
                );
            } else {
                eprintln!("检测更新失败：{err}");
            }
            return Ok(1);
        }
    };

    let current = update::current_version();
    let latest = release.version().to_string();
    let available = update::is_newer(&latest, current);

    if !available {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "update_available": false,
                    "current": current,
                    "latest": latest,
                    "release_url": release.html_url,
                }))?
            );
        } else {
            println!("当前已是最新版本 v{current}（最新发布 v{latest}）");
        }
        return Ok(0);
    }

    if args.check {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "update_available": true,
                    "current": current,
                    "latest": latest,
                    "release_url": release.html_url,
                    "changelog": release.changelog(),
                }))?
            );
        } else {
            println!("发现新版本 v{latest}（当前 v{current}）");
            println!("{}", release.html_url);
            let notes = release.changelog();
            if !notes.trim().is_empty() {
                println!("\n更新日志：\n{notes}");
            }
            println!("\n执行 hurt upgrade 即可一键升级");
        }
        return Ok(0);
    }

    if !args.json {
        println!("发现新版本 v{latest}（当前 v{current}）");
        let notes = release.changelog();
        if !notes.trim().is_empty() {
            println!("\n更新日志：\n{notes}\n");
        }
    }

    if !args.yes && !confirm(&format!("确认升级到 v{latest}？"))? {
        println!("已取消");
        return Ok(0);
    }

    let replaced = update::perform_self_update(&release)?;
    if args.json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({
                "ok": true,
                "updated": true,
                "from": current,
                "to": latest,
                "binary": replaced.to_string_lossy(),
            }))?
        );
    } else {
        println!("已升级到 v{latest}：{}", replaced.display());
        println!("重新启动 hurt 即可生效");
    }
    Ok(0)
}

fn cmd_doctor(config: &AppConfig, local_root: &Path, args: DoctorArgs) -> Result<i32> {
    let update_status = if args.check_updates {
        Some(update::check(Duration::from_secs(10)))
    } else {
        None
    };
    let report = setup::build_doctor_report(
        &config.hurl_bin,
        &config.config_path,
        &config.global_dir,
        local_root,
        update_status,
    );

    if args.json {
        println!("{}", serde_json::to_string_pretty(&report)?);
    } else {
        println!("hurt 版本: {}", report.hurt_version);
        println!(
            "Hurl 引擎: {}",
            report
                .hurl
                .version
                .clone()
                .unwrap_or_else(|| "未检测到 hurl".to_string())
        );
        if let Some(path) = &report.hurl.path {
            println!("Hurl 路径: {path}");
        }
        println!(
            "配置文件: {} ({})",
            report.config_path,
            if report.config_exists {
                "已存在"
            } else {
                "未创建"
            }
        );
        println!(
            "全局目录: {} ({})",
            report.global_dir,
            if report.global_dir_writable {
                "可写"
            } else {
                "不可写"
            }
        );
        println!(
            "hurl 安装方式: {} {}",
            report.installer.label(),
            report.install_command.clone().unwrap_or_default()
        );
        if let Some(status) = &report.update {
            match (&status.latest, &status.error) {
                (Some(latest), _) if status.update_available => {
                    println!("新版本: v{latest}（当前 v{}）", status.current);
                }
                (Some(latest), _) => println!("新版本: 无（最新 v{latest}）"),
                (None, Some(err)) => println!("新版本: 检测失败（{err}）"),
                _ => {}
            }
        }
        for hint in &report.hints {
            println!("提示: {hint}");
        }
    }

    Ok(if report.hurl.available { 0 } else { 1 })
}

fn cmd_setup(args: SetupArgs) -> Result<i32> {
    let status = setup::detect_hurl("hurl");
    if status.available {
        let version = status
            .version
            .clone()
            .unwrap_or_else(|| "未知版本".to_string());
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "already_installed": true,
                    "hurl_version": version,
                }))?
            );
        } else {
            println!("已检测到 hurl（{version}），无需安装");
        }
        return Ok(0);
    }

    let installer = setup::detect_installer();
    let Some(command_line) = installer.command_line() else {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": false,
                    "installer": installer,
                    "hint": installer.manual_hint(),
                }))?
            );
        } else {
            eprintln!("{}", installer.manual_hint());
        }
        return Ok(1);
    };

    if args.print {
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "command": command_line,
                }))?
            );
        } else {
            println!("{command_line}");
        }
        return Ok(0);
    }

    if !args.yes && !confirm(&format!("将执行 {command_line} 安装 hurl，确认？"))? {
        println!("已取消");
        return Ok(0);
    }

    setup::install_hurl(installer)?;
    let after = setup::detect_hurl("hurl");
    if after.available {
        let version = after
            .version
            .clone()
            .unwrap_or_else(|| "未知版本".to_string());
        if args.json {
            println!(
                "{}",
                serde_json::to_string_pretty(&serde_json::json!({
                    "ok": true,
                    "installed": true,
                    "hurl_version": version,
                    "command": command_line,
                }))?
            );
        } else {
            println!("hurl 安装完成：{version}");
        }
        return Ok(0);
    }

    eprintln!("安装命令已执行，但仍未检测到 hurl，请检查 PATH 后重试");
    Ok(1)
}

const HURT_SKILL_MD: &str = r#"---"
name: hurt
description: Manage, inspect, edit, and execute local or global Hurl API requests via the `hurt` CLI with structured JSON output. Use when the user asks to list, create, update, move, delete, run, or verify `.hurl` API collections managed by `hurt`.
---

# hurt CLI — Agent Workflow Guide

`hurt` shares the exact same local workspace and global `.hurl` collection (`~/.config/hurt/global` by default) between its TUI and CLI. Always pass `--json` when invoking `hurt` commands so output is machine-readable.

## Core Commands

1. **Discover workspace, APIs, groups & env files**
   - `hurt info --json` — inspect active `local_dir`, `global_dir`, `config_path`, and `hurl` version
   - `hurt list --json` — list all APIs (`--scope all|local|global`, `--group <dir>`, `--search <kw>`)
   - `hurt show <id-or-name> --json` — read full `.hurl` source & metadata (supports `local:...` / `global:...`)
   - `hurt env --json` — list available `.env` / `.vars` files
   - `hurt group list --json` — list all groups

2. **Create, update, organize & delete APIs**
   - Create from stdin (recommended for multi-line `.hurl`):
     ```bash
     hurt add user-list --scope local --group users --stdin --json << 'EOF'
     GET http://localhost:8080/api/users
     Accept: application/json

     HTTP 200
     [Asserts]
     jsonpath "$.code" == 0
     EOF
     ```
   - Update existing API: `hurt update <target> --stdin --json << 'EOF' ... EOF`
   - Group & file operations: `hurt group add <name> --scope local|global`, `hurt mv <target> --group <dir> --to-scope global`, `hurt cp <target> --to-scope global`, `hurt rename <target> <new_name>`, `hurt rm <target>`

3. **Execute & verify APIs**
   - Run single or multiple targets: `hurt run <target...> --json`
   - Run by group or all: `hurt run --group users --scope local --json` / `hurt run --all --scope local --json`
   - Inject env file & runtime variable overrides: `hurt run <target> --env local.env -V token=abc -V host=http://localhost:8080 --json`
   - Generate HTML report for human review: `hurt run <target> --html /tmp/hurt-report --json`

## Exit Codes
- `0`: Command succeeded and all executed Hurl assertions passed.
- `1`: Invalid arguments, ambiguous target, or I/O error.
- `2`: One or more executed Hurl requests or assertions failed (inspect `results[].entries[].asserts` and `raw_stderr`).
"#;
