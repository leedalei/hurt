use crate::i18n::Language;
use anyhow::{anyhow, Context, Result};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Scope {
    Local,
    Global,
}

impl Scope {
    pub fn title(self) -> &'static str {
        self.title_in(Language::Zh)
    }

    pub fn title_in(self, lang: Language) -> &'static str {
        match (self, lang) {
            (Scope::Local, Language::Zh) => "当前目录",
            (Scope::Global, Language::Zh) => "全局共享",
            (Scope::Local, Language::En) => "Local",
            (Scope::Global, Language::En) => "Global",
        }
    }

    pub fn other(self) -> Self {
        match self {
            Scope::Local => Scope::Global,
            Scope::Global => Scope::Local,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopeFilter {
    All,
    LocalOnly,
    GlobalOnly,
}

impl ScopeFilter {
    pub fn next(self) -> Self {
        match self {
            ScopeFilter::All => ScopeFilter::LocalOnly,
            ScopeFilter::LocalOnly => ScopeFilter::GlobalOnly,
            ScopeFilter::GlobalOnly => ScopeFilter::All,
        }
    }

    pub fn label_in(self, lang: Language) -> &'static str {
        match (self, lang) {
            (ScopeFilter::All, Language::Zh) => "全部",
            (ScopeFilter::LocalOnly, Language::Zh) => "仅当前",
            (ScopeFilter::GlobalOnly, Language::Zh) => "仅全局",
            (ScopeFilter::All, Language::En) => "All",
            (ScopeFilter::LocalOnly, Language::En) => "Local",
            (ScopeFilter::GlobalOnly, Language::En) => "Global",
        }
    }

    pub fn includes(self, scope: Scope) -> bool {
        match self {
            ScopeFilter::All => true,
            ScopeFilter::LocalOnly => scope == Scope::Local,
            ScopeFilter::GlobalOnly => scope == Scope::Global,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TreeNodeKind {
    ScopeHeader,
    Group,
    Api { method: String, url: String },
}

#[derive(Debug, Clone)]
pub struct TreeNode {
    pub scope: Scope,
    pub kind: TreeNodeKind,
    pub name: String,
    pub path: PathBuf,
    pub depth: usize,
    pub api_count: usize,
}

#[derive(Debug, Clone)]
pub struct GroupOption {
    pub label: String,
    pub path: PathBuf,
}

#[derive(Debug, Clone)]
pub struct EnvOption {
    pub label: String,
    pub path: PathBuf,
}

const IGNORED_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "target",
    "node_modules",
    "build",
    "dist",
    ".idea",
    ".vscode",
    ".gradle",
    ".mvn",
    "__pycache__",
    ".venv",
    "venv",
    ".hurl-report",
    "hurl-report",
];

pub fn is_ignored_dir_name(name: &str) -> bool {
    IGNORED_DIRS.contains(&name)
}

pub fn build_tree(
    local_root: &Path,
    global_root: &Path,
    scope_filter: ScopeFilter,
    collapsed_dirs: &HashSet<PathBuf>,
    search_query: &str,
) -> Vec<TreeNode> {
    let mut nodes = Vec::new();
    let query = search_query.trim().to_ascii_lowercase();

    let scopes = [(Scope::Local, local_root), (Scope::Global, global_root)];

    for (scope, root) in scopes {
        if !scope_filter.includes(scope) {
            continue;
        }
        let mut child_nodes = Vec::new();
        let total_apis = collect_dir_nodes(
            scope,
            root,
            root,
            1,
            collapsed_dirs,
            &query,
            &mut child_nodes,
        );
        nodes.push(TreeNode {
            scope,
            kind: TreeNodeKind::ScopeHeader,
            name: scope.title().to_string(),
            path: root.to_path_buf(),
            depth: 0,
            api_count: total_apis,
        });
        if !collapsed_dirs.contains(root) || !query.is_empty() {
            nodes.extend(child_nodes);
        }
    }

    nodes
}

fn collect_dir_nodes(
    scope: Scope,
    root: &Path,
    dir: &Path,
    depth: usize,
    collapsed_dirs: &HashSet<PathBuf>,
    query: &str,
    out: &mut Vec<TreeNode>,
) -> usize {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return 0,
    };

    let mut dirs_list = Vec::new();
    let mut files_list = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_string();
        if path.is_dir() {
            if is_ignored_dir_name(&name) || name.starts_with('.') {
                continue;
            }
            dirs_list.push((name, path));
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|ext| ext.eq_ignore_ascii_case("hurl"))
            .unwrap_or(false)
        {
            files_list.push((name, path));
        }
    }

    dirs_list.sort_by_key(|a| a.0.to_ascii_lowercase());
    files_list.sort_by_key(|a| a.0.to_ascii_lowercase());

    let mut total_apis = 0;

    for (name, path) in dirs_list {
        let mut sub_nodes = Vec::new();
        let sub_count = collect_dir_nodes(
            scope,
            root,
            &path,
            depth + 1,
            collapsed_dirs,
            query,
            &mut sub_nodes,
        );

        let dir_is_empty = is_empty_dir(&path);
        let show_group = if query.is_empty() {
            // Keep empty directories visible in Global scope or when explicitly created under Local root
            // (while avoiding flooding Local with unrelated source code directories)
            sub_count > 0 || (scope == Scope::Global) || (depth == 1 && dir_is_empty)
        } else {
            sub_count > 0 || name.to_ascii_lowercase().contains(query)
        };

        if show_group {
            total_apis += sub_count;
            out.push(TreeNode {
                scope,
                kind: TreeNodeKind::Group,
                name,
                path: path.clone(),
                depth,
                api_count: sub_count,
            });
            if !collapsed_dirs.contains(&path) || !query.is_empty() {
                out.extend(sub_nodes);
            }
        }
    }

    for (name, path) in files_list {
        let (method, url) = parse_hurl_summary(&path);
        let display_name = name.strip_suffix(".hurl").unwrap_or(&name).to_string();
        if !query.is_empty() {
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .to_ascii_lowercase();
            let matched = display_name.to_ascii_lowercase().contains(query)
                || rel.contains(query)
                || method.to_ascii_lowercase().contains(query)
                || url.to_ascii_lowercase().contains(query);
            if !matched {
                continue;
            }
        }
        total_apis += 1;
        out.push(TreeNode {
            scope,
            kind: TreeNodeKind::Api { method, url },
            name: display_name,
            path,
            depth,
            api_count: 1,
        });
    }

    total_apis
}

fn is_empty_dir(path: &Path) -> bool {
    fs::read_dir(path)
        .map(|mut it| it.next().is_none())
        .unwrap_or(false)
}

pub fn parse_hurl_summary(path: &Path) -> (String, String) {
    let content = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(_) => return ("HTTP".to_string(), String::new()),
    };
    parse_hurl_summary_from_str(&content)
}

pub fn parse_hurl_summary_from_str(content: &str) -> (String, String) {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let mut parts = trimmed.split_whitespace();
        if let (Some(method), Some(url)) = (parts.next(), parts.next()) {
            if is_http_method(method) {
                return (method.to_ascii_uppercase(), url.to_string());
            }
        }
    }
    ("HTTP".to_string(), String::new())
}

fn is_http_method(token: &str) -> bool {
    matches!(
        token.to_ascii_uppercase().as_str(),
        "GET" | "POST" | "PUT" | "DELETE" | "PATCH" | "HEAD" | "OPTIONS" | "CONNECT" | "TRACE"
    )
}

pub fn list_group_options(local_root: &Path, global_root: &Path) -> Vec<GroupOption> {
    let mut options = Vec::new();

    for (scope, root) in [(Scope::Local, local_root), (Scope::Global, global_root)] {
        options.push(GroupOption {
            label: format!("[{}] / (根目录)", scope.title()),
            path: root.to_path_buf(),
        });

        let mut sub_dirs = Vec::new();
        for entry in WalkDir::new(root)
            .min_depth(1)
            .max_depth(5)
            .into_iter()
            .filter_entry(|e| {
                if !e.file_type().is_dir() {
                    return false;
                }
                let name = e.file_name().to_string_lossy();
                !is_ignored_dir_name(&name) && !name.starts_with('.')
            })
            .flatten()
        {
            let path = entry.path().to_path_buf();
            if scope == Scope::Local && !dir_has_hurl_or_empty(&path) {
                continue;
            }
            if let Ok(rel) = path.strip_prefix(root) {
                sub_dirs.push((rel.to_string_lossy().to_string(), path));
            }
        }
        sub_dirs.sort_by(|a, b| a.0.cmp(&b.0));
        for (rel, path) in sub_dirs {
            options.push(GroupOption {
                label: format!("[{}] {}", scope.title(), rel),
                path,
            });
        }
    }

    options
}

fn dir_has_hurl_or_empty(dir: &Path) -> bool {
    if is_empty_dir(dir) {
        return true;
    }
    for entry in WalkDir::new(dir).max_depth(3).into_iter().flatten() {
        if entry.file_type().is_file()
            && entry
                .path()
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.eq_ignore_ascii_case("hurl"))
                .unwrap_or(false)
        {
            return true;
        }
    }
    false
}

pub fn list_env_options(local_root: &Path, global_root: &Path) -> Vec<EnvOption> {
    let mut envs = Vec::new();
    for (scope, root) in [(Scope::Local, local_root), (Scope::Global, global_root)] {
        for entry in WalkDir::new(root)
            .max_depth(3)
            .into_iter()
            .filter_entry(|e| {
                if e.file_type().is_dir() {
                    let name = e.file_name().to_string_lossy();
                    !is_ignored_dir_name(&name)
                } else {
                    true
                }
            })
            .flatten()
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy().to_string();
            let is_env_file = file_name.ends_with(".env")
                || file_name.ends_with(".vars")
                || file_name.starts_with(".env.")
                || file_name == ".env";
            if is_env_file {
                let rel = entry
                    .path()
                    .strip_prefix(root)
                    .unwrap_or_else(|_| entry.path())
                    .to_string_lossy()
                    .to_string();
                envs.push(EnvOption {
                    label: format!("[{}] {}", scope.title(), rel),
                    path: entry.path().to_path_buf(),
                });
            }
        }
    }
    envs.sort_by(|a, b| a.label.cmp(&b.label));
    envs
}

pub fn create_api(target_dir: &Path, raw_name: &str, method: &str, url: &str) -> Result<PathBuf> {
    let clean = sanitize_name(raw_name)?;
    let file_name = if clean.ends_with(".hurl") {
        clean
    } else {
        format!("{clean}.hurl")
    };
    fs::create_dir_all(target_dir)?;
    let path = target_dir.join(file_name);
    if path.exists() {
        return Err(anyhow!("目标文件已存在: {}", path.display()));
    }

    let target_url = if url.trim().is_empty() {
        "http://localhost:8080/api/example"
    } else {
        url.trim()
    };
    let method_upper = method.to_ascii_uppercase();
    let template = if matches!(method_upper.as_str(), "POST" | "PUT" | "PATCH") {
        format!(
            "# {raw_name}\n\
{method_upper} {target_url}\n\
Content-Type: application/json\n\
{{\n\
  \"key\": \"value\"\n\
}}\n\
\n\
HTTP 200\n\
[Asserts]\n\
status == 200\n"
        )
    } else {
        format!(
            "# {raw_name}\n\
{method_upper} {target_url}\n\
Accept: application/json\n\
\n\
HTTP 200\n\
[Asserts]\n\
status == 200\n"
        )
    };

    fs::write(&path, template).with_context(|| format!("创建文件失败: {}", path.display()))?;
    Ok(path)
}

pub fn create_group(parent_dir: &Path, raw_name: &str) -> Result<PathBuf> {
    let clean = sanitize_name(raw_name)?;
    let path = parent_dir.join(clean);
    if path.exists() {
        return Err(anyhow!("分组目录已存在: {}", path.display()));
    }
    fs::create_dir_all(&path).with_context(|| format!("创建分组失败: {}", path.display()))?;
    Ok(path)
}

pub fn rename_entry(path: &Path, raw_new_name: &str, is_api: bool) -> Result<PathBuf> {
    let clean = sanitize_name(raw_new_name)?;
    let final_name = if is_api && !clean.ends_with(".hurl") {
        format!("{clean}.hurl")
    } else {
        clean
    };
    let parent = path.parent().ok_or_else(|| anyhow!("无法确定父目录"))?;
    let new_path = parent.join(final_name);
    if new_path == path {
        return Ok(new_path);
    }
    if new_path.exists() {
        return Err(anyhow!("目标名称已存在: {}", new_path.display()));
    }
    fs::rename(path, &new_path).with_context(|| format!("重命名失败: {}", path.display()))?;
    Ok(new_path)
}

pub fn move_api_to_dir(src: &Path, target_dir: &Path) -> Result<PathBuf> {
    let file_name = src.file_name().ok_or_else(|| anyhow!("非法源文件路径"))?;
    fs::create_dir_all(target_dir)?;
    let dest = target_dir.join(file_name);
    if dest == src {
        return Ok(dest);
    }
    if dest.exists() {
        return Err(anyhow!("目标分组已存在同名文件: {}", dest.display()));
    }
    if fs::rename(src, &dest).is_err() {
        fs::copy(src, &dest)?;
        fs::remove_file(src)?;
    }
    Ok(dest)
}

pub fn copy_api_to_dir(src: &Path, target_dir: &Path) -> Result<PathBuf> {
    let stem = src
        .file_stem()
        .and_then(|s| s.to_str())
        .ok_or_else(|| anyhow!("非法文件名"))?;
    fs::create_dir_all(target_dir)?;
    let mut dest = target_dir.join(format!("{stem}.hurl"));
    let mut counter = 1usize;
    while dest.exists() {
        dest = target_dir.join(format!("{stem}_copy{counter}.hurl"));
        counter += 1;
    }
    fs::copy(src, &dest).with_context(|| format!("复制文件失败: {}", dest.display()))?;
    Ok(dest)
}

pub fn duplicate_api(src: &Path) -> Result<PathBuf> {
    let parent = src.parent().ok_or_else(|| anyhow!("无法确定父目录"))?;
    copy_api_to_dir(src, parent)
}

pub fn delete_entry(path: &Path, is_dir: bool) -> Result<()> {
    if is_dir {
        fs::remove_dir_all(path).with_context(|| format!("删除分组失败: {}", path.display()))?;
    } else {
        fs::remove_file(path).with_context(|| format!("删除文件失败: {}", path.display()))?;
    }
    Ok(())
}

fn sanitize_name(raw: &str) -> Result<String> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(anyhow!("名称不能为空"));
    }
    if trimmed.contains('/') || trimmed.contains('\\') || trimmed == "." || trimmed == ".." {
        return Err(anyhow!("名称不能包含路径分隔符或相对路径"));
    }
    Ok(trimmed.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_workspace(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("hurt-test-{tag}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn dual_scope_tree_and_crud_flow() {
        let base = temp_workspace("crud");
        let local = base.join("local");
        let global = base.join("global");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&global).unwrap();

        let grp = create_group(&local, "user").unwrap();
        let api = create_api(&grp, "list", "POST", "http://localhost:8080/users").unwrap();
        let global_api = create_api(&global, "ping", "GET", "http://localhost:8080/ping").unwrap();

        let collapsed = HashSet::new();
        let tree = build_tree(&local, &global, ScopeFilter::All, &collapsed, "");
        assert!(tree.iter().any(|n| n.path == api));
        assert!(tree.iter().any(|n| n.path == global_api));

        let renamed = rename_entry(&api, "users_create", true).unwrap();
        assert!(renamed.ends_with("users_create.hurl"));

        let moved = move_api_to_dir(&renamed, &global).unwrap();
        assert_eq!(moved.parent().unwrap(), global.as_path());

        let dup = duplicate_api(&moved).unwrap();
        assert!(dup.exists());

        delete_entry(&dup, false).unwrap();
        assert!(!dup.exists());

        let _ = fs::remove_dir_all(&base);
    }
}
