use crate::clipboard::copy_to_clipboard;
use crate::config::{Action, AppConfig};
use crate::editor::TextEditor;
use crate::i18n::{t, Language, UiDensity};
use crate::runner::{execute_hurl, generate_and_open_html_report, RunResult};
use crate::setup;
use crate::theme::{Theme, ThemeMode, ThemePreset};
use crate::update::{self, UpdateNotice, UpdateStatus, UpgradeOutcome};
use crate::workspace::{
    build_tree, copy_api_to_dir, create_api, create_group, delete_entry, duplicate_api,
    list_env_options, list_group_options, move_api_to_dir, parse_hurl_summary_from_str,
    rename_entry, EnvOption, GroupOption, Scope, ScopeFilter, TreeNode, TreeNodeKind,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FocusPane {
    Sidebar,
    Request,
    Response,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResponseTab {
    Body,
    Headers,
    Asserts,
    Raw,
}

impl ResponseTab {
    pub fn index(self) -> usize {
        match self {
            ResponseTab::Body => 0,
            ResponseTab::Headers => 1,
            ResponseTab::Asserts => 2,
            ResponseTab::Raw => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Info,
    Success,
    Error,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub kind: ToastKind,
    pub created_at: Instant,
}

#[derive(Debug, Clone)]
pub enum ExternalEditRequest {
    ApiFile(PathBuf),
    ConfigFile(PathBuf),
}

pub const HTTP_METHODS: &[&str] = &["GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS"];

#[derive(Debug, Clone)]
pub enum Modal {
    NewApi {
        target_dir: PathBuf,
        target_scope: Scope,
        name: String,
        method_idx: usize,
        url: String,
        active_field: usize,
    },
    NewGroup {
        parent_dir: PathBuf,
        parent_scope: Scope,
        name: String,
    },
    Rename {
        target_path: PathBuf,
        is_api: bool,
        name: String,
    },
    MoveApi {
        src_path: PathBuf,
        options: Vec<GroupOption>,
        selected: usize,
    },
    DeleteConfirm {
        target_path: PathBuf,
        label: String,
        is_dir: bool,
    },
    SelectEnv {
        options: Vec<Option<EnvOption>>,
        selected: usize,
    },
    SelectTheme {
        selected: usize,
        original: ThemePreset,
    },
    Settings {
        selected: usize,
        editing_global_dir: Option<String>,
    },
    Update {
        state: UpdateState,
        scroll: u16,
    },
    Help {
        scroll: u16,
    },
}

/// 检查更新面板的状态机
#[derive(Debug, Clone)]
pub enum UpdateState {
    Checking,
    UpToDate {
        latest: String,
    },
    Available {
        latest: String,
        url: String,
        changelog: String,
    },
    Upgrading,
    Done {
        version: String,
    },
    Failed {
        message: String,
    },
}

pub struct App {
    pub config: AppConfig,
    pub local_root: PathBuf,
    pub scope_filter: ScopeFilter,
    pub collapsed_dirs: HashSet<PathBuf>,
    pub search_query: String,
    pub search_active: bool,

    pub nodes: Vec<TreeNode>,
    pub selected_idx: usize,
    pub sidebar_scroll: usize,

    pub current_api_path: Option<PathBuf>,
    pub current_api_content: String,
    pub current_api_method: String,
    pub current_api_url: String,
    pub request_scroll: u16,

    pub inline_editor: Option<TextEditor>,

    pub focus: FocusPane,
    pub zoomed: bool,
    pub sidebar_percent: u16,
    pub request_percent: u16,
    pub resolved_theme: ThemePreset,
    pub language: Language,
    pub density: UiDensity,

    pub response_tab: ResponseTab,
    pub response_scroll: u16,
    pub response_entry_idx: usize,

    pub selected_env: Option<EnvOption>,
    pub results: HashMap<PathBuf, RunResult>,
    pub running_paths: HashSet<PathBuf>,
    pub spinner_tick: usize,

    pub modal: Option<Modal>,
    pub toast: Option<Toast>,
    pub should_quit: bool,
    pub pending_external_edit: Option<ExternalEditRequest>,
    pub update_notice: Option<UpdateNotice>,

    run_tx: Sender<RunResult>,
    run_rx: Receiver<RunResult>,
    update_rx: Option<Receiver<UpdateNotice>>,
    update_status_rx: Option<Receiver<UpdateStatus>>,
    upgrade_rx: Option<Receiver<UpgradeOutcome>>,
    override_global_dir: Option<PathBuf>,
    override_theme: Option<ThemeMode>,
}

impl App {
    pub fn new(config: AppConfig, local_root: PathBuf) -> Self {
        let (run_tx, run_rx) = mpsc::channel();
        // 启动时后台静默检查新版本（不阻塞 UI）；可用 HURT_NO_UPDATE_CHECK=1 或配置项关闭
        let update_rx = if config.check_updates && std::env::var("HURT_NO_UPDATE_CHECK").is_err() {
            Some(update::spawn_background_check())
        } else {
            None
        };
        let sidebar_percent = config.sidebar_percent;
        let request_percent = config.request_percent;
        let resolved_theme = config.theme.resolve();
        let language = config.language;
        let density = config.density;

        let mut app = Self {
            config,
            local_root,
            scope_filter: ScopeFilter::All,
            collapsed_dirs: HashSet::new(),
            search_query: String::new(),
            search_active: false,
            nodes: Vec::new(),
            selected_idx: 0,
            sidebar_scroll: 0,
            current_api_path: None,
            current_api_content: String::new(),
            current_api_method: String::new(),
            current_api_url: String::new(),
            request_scroll: 0,
            inline_editor: None,
            focus: FocusPane::Sidebar,
            zoomed: false,
            sidebar_percent,
            request_percent,
            resolved_theme,
            language,
            density,
            response_tab: ResponseTab::Body,
            response_scroll: 0,
            response_entry_idx: 0,
            selected_env: None,
            results: HashMap::new(),
            running_paths: HashSet::new(),
            spinner_tick: 0,
            modal: None,
            toast: None,
            should_quit: false,
            pending_external_edit: None,
            update_notice: None,
            run_tx,
            run_rx,
            update_rx,
            update_status_rx: None,
            upgrade_rx: None,
            override_global_dir: None,
            override_theme: None,
        };

        app.refresh_tree(None);
        if let Some(idx) = app
            .nodes
            .iter()
            .position(|node| matches!(node.kind, TreeNodeKind::Api { .. }))
        {
            app.selected_idx = idx;
            app.sync_selected_api();
        }

        app.restore_remembered_env();

        app
    }

    /// 从配置恢复当前工作目录上次选中的环境变量文件（文件已不存在则忽略）
    pub fn restore_remembered_env(&mut self) {
        let Some(path) = self.config.remembered_env(&self.local_root) else {
            return;
        };
        if !path.exists() {
            return;
        }
        let options = list_env_options(&self.local_root, &self.config.global_dir);
        if let Some(found) = options.into_iter().find(|opt| opt.path == path) {
            self.selected_env = Some(found);
        }
    }

    /// 记录启动时的 CLI 覆盖项（刷新重读配置时需要保留）
    pub fn with_overrides(mut self, global_dir: Option<PathBuf>, theme: Option<ThemeMode>) -> Self {
        self.override_global_dir = global_dir;
        self.override_theme = theme;
        self
    }

    pub fn theme(&self) -> Theme {
        self.resolved_theme.palette()
    }

    pub fn tick(&mut self) -> bool {
        let mut changed = false;

        if let Some(rx) = &self.update_rx {
            if let Ok(notice) = rx.try_recv() {
                let key = self.config.keymap.primary_key(Action::CheckUpdate);
                let message = if self.language.is_en() {
                    format!(
                        "New version: v{} · press {key} to check & upgrade",
                        notice.latest
                    )
                } else {
                    format!("发现新版本: v{} · 按 {key} 检查并升级", notice.latest)
                };
                self.update_notice = Some(notice);
                self.set_toast(message, ToastKind::Info);
                changed = true;
            }
        }

        // 手动检查更新的结果
        if let Some(status) = self
            .update_status_rx
            .as_ref()
            .and_then(|rx| rx.try_recv().ok())
        {
            self.update_status_rx = None;
            let new_state = match (&status.latest, &status.error) {
                (Some(latest), _) if status.update_available => {
                    let url = status.release_url.clone().unwrap_or_default();
                    self.update_notice = Some(UpdateNotice {
                        latest: latest.clone(),
                    });
                    UpdateState::Available {
                        latest: latest.clone(),
                        url,
                        changelog: status.changelog.clone().unwrap_or_default(),
                    }
                }
                (Some(latest), _) => UpdateState::UpToDate {
                    latest: latest.clone(),
                },
                (None, Some(err)) => UpdateState::Failed {
                    message: err.clone(),
                },
                (None, None) => UpdateState::Failed {
                    message: t(self.language, "未知错误", "Unknown error").to_string(),
                },
            };
            if let Some(Modal::Update { state, .. }) = &mut self.modal {
                *state = new_state;
            }
            changed = true;
        }

        // 一键升级的结果
        if let Some(outcome) = self.upgrade_rx.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.upgrade_rx = None;
            match outcome {
                UpgradeOutcome::Success { version } => {
                    self.update_notice = None;
                    if let Some(Modal::Update { state, .. }) = &mut self.modal {
                        *state = UpdateState::Done {
                            version: version.clone(),
                        };
                    }
                    self.set_toast(
                        format!(
                            "{}: v{version}",
                            t(self.language, "已升级到", "Upgraded to")
                        ),
                        ToastKind::Success,
                    );
                }
                UpgradeOutcome::Failed(message) => {
                    if let Some(Modal::Update { state, .. }) = &mut self.modal {
                        *state = UpdateState::Failed {
                            message: message.clone(),
                        };
                    }
                    self.set_toast(
                        format!(
                            "{}: {message}",
                            t(self.language, "升级失败", "Upgrade failed")
                        ),
                        ToastKind::Error,
                    );
                }
            }
            changed = true;
        }
        if !self.running_paths.is_empty() {
            self.spinner_tick = self.spinner_tick.wrapping_add(1);
            changed = true;
        }

        while let Ok(result) = self.run_rx.try_recv() {
            changed = true;
            let path = result.api_path.clone();
            self.running_paths.remove(&path);
            let ok = result.success;
            let time_ms = result.total_time_ms;
            let status_text = result
                .entries
                .last()
                .and_then(|e| e.status)
                .map(|s| format!("HTTP {s}"))
                .unwrap_or_else(|| format!("exit {}", result.exit_code));
            let is_current = self.current_api_path.as_ref() == Some(&path);
            self.results.insert(path, result);
            if is_current {
                self.response_scroll = 0;
                self.response_entry_idx = 0;
            }
            if ok {
                self.set_toast(
                    format!(
                        "{}：{status_text} · {time_ms}ms",
                        t(self.language, "执行成功", "Success")
                    ),
                    ToastKind::Success,
                );
            } else {
                self.set_toast(
                    if self.language.is_en() {
                        format!("Failed: {status_text} · {time_ms}ms (3 Asserts / 4 Raw)")
                    } else {
                        format!("执行未通过：{status_text} · {time_ms}ms（按 3 看断言 / 4 看日志）")
                    },
                    ToastKind::Error,
                );
            }
        }

        if let Some(toast) = &self.toast {
            if toast.created_at.elapsed() > Duration::from_secs(4) {
                self.toast = None;
                changed = true;
            }
        }
        changed
    }

    pub fn set_toast(&mut self, message: impl Into<String>, kind: ToastKind) {
        self.toast = Some(Toast {
            message: message.into(),
            kind,
            created_at: Instant::now(),
        });
    }

    /// 全量刷新：重读配置（全局目录 / 主题 / 键位）、重新扫描本地与全局目录树、
    /// 重新加载当前 API 内容，并清理已失效的环境变量选择与执行结果。
    pub fn reload_workspace(&mut self) {
        let mut notes: Vec<String> = Vec::new();

        // 1. 配置与全局信息（保留启动时的 CLI 覆盖项）
        let prev_global_dir = self.config.global_dir.clone();
        match AppConfig::load(
            Some(self.config.config_path.clone()),
            self.override_global_dir.clone(),
            self.override_theme,
        ) {
            Ok(new_cfg) => {
                self.sidebar_percent = new_cfg.sidebar_percent;
                self.request_percent = new_cfg.request_percent;
                self.resolved_theme = new_cfg.theme.resolve();
                self.language = new_cfg.language;
                self.density = new_cfg.density;
                self.config = new_cfg;
                if self.config.global_dir != prev_global_dir {
                    notes.push(format!(
                        "{}: {}",
                        t(self.language, "全局目录已更新", "Global dir updated"),
                        self.config.global_dir.display()
                    ));
                }
            }
            Err(err) => notes.push(format!(
                "{}: {err}",
                t(self.language, "配置重载失败", "Config reload failed")
            )),
        }

        // 2. 已选环境变量文件可能已被删除
        if let Some(env) = self.selected_env.clone() {
            if !env.path.exists() {
                self.selected_env = None;
                if let Err(err) = self.config.save_env_memory(&self.local_root, None) {
                    notes.push(format!(
                        "{}: {err}",
                        t(
                            self.language,
                            "清除环境变量记忆失败",
                            "Failed to clear env memory"
                        )
                    ));
                }
                notes.push(
                    t(
                        self.language,
                        "已选环境变量文件不存在，已取消选择并清除记忆",
                        "Selected env file is gone, cleared and forgotten",
                    )
                    .to_string(),
                );
            }
        }
        if self.selected_env.is_none() {
            self.restore_remembered_env();
        }

        // 3. 重新扫描本地 + 全局目录树
        self.refresh_tree(None);

        // 4. 当前 API 内容从磁盘重新读取
        if let Some(path) = self.current_api_path.clone() {
            if path.exists() {
                self.load_api_file(&path);
            } else {
                self.current_api_path = None;
                self.current_api_content.clear();
                self.current_api_method.clear();
                self.current_api_url.clear();
                self.request_scroll = 0;
                self.response_scroll = 0;
                self.response_entry_idx = 0;
            }
        }

        // 5. 清理已删除文件的执行结果与运行中标记
        self.results.retain(|path, _| path.exists());
        self.running_paths.retain(|path| path.exists());

        // 6. hurl 引擎状态
        if !setup::detect_hurl(&self.config.hurl_bin).available {
            notes.push(
                t(
                    self.language,
                    "未检测到 hurl，可执行 hurt setup 安装",
                    "hurl not found, run hurt setup",
                )
                .to_string(),
            );
        }

        // 7. 汇总提示
        let (local_count, global_count) = self.api_counts();
        let mut message = format!(
            "{}: {} {} / {} {}",
            t(self.language, "已刷新", "Refreshed"),
            local_count,
            t(self.language, "本地", "local"),
            global_count,
            t(self.language, "全局", "global"),
        );
        for note in &notes {
            message.push_str(" · ");
            message.push_str(note);
        }
        let kind = if notes.is_empty() {
            ToastKind::Success
        } else {
            ToastKind::Info
        };
        self.set_toast(message, kind);
    }

    /// 当前可见列表中的本地 / 全局 API 数量
    pub fn api_counts(&self) -> (usize, usize) {
        let mut local = 0usize;
        let mut global = 0usize;
        for node in &self.nodes {
            if matches!(node.kind, TreeNodeKind::Api { .. }) {
                match node.scope {
                    Scope::Local => local += 1,
                    Scope::Global => global += 1,
                }
            }
        }
        (local, global)
    }

    pub fn refresh_tree(&mut self, focus_path: Option<PathBuf>) {
        let prev_path = focus_path.or_else(|| self.selected_node().map(|n| n.path.clone()));
        self.nodes = build_tree(
            &self.local_root,
            &self.config.global_dir,
            self.scope_filter,
            &self.collapsed_dirs,
            &self.search_query,
        );
        if self.nodes.is_empty() {
            self.selected_idx = 0;
        } else if let Some(target) = prev_path {
            if let Some(pos) = self.nodes.iter().position(|n| n.path == target) {
                self.selected_idx = pos;
            } else {
                self.selected_idx = self.selected_idx.min(self.nodes.len() - 1);
            }
        } else {
            self.selected_idx = self.selected_idx.min(self.nodes.len() - 1);
        }
        self.sync_selected_api();
    }

    pub fn selected_node(&self) -> Option<&TreeNode> {
        self.nodes.get(self.selected_idx)
    }

    pub fn current_result(&self) -> Option<&RunResult> {
        let path = self.current_api_path.as_ref()?;
        self.results.get(path)
    }

    pub fn is_current_running(&self) -> bool {
        self.current_api_path
            .as_ref()
            .map(|p| self.running_paths.contains(p))
            .unwrap_or(false)
    }

    pub fn sync_selected_api(&mut self) {
        let maybe_api = self.selected_node().and_then(|node| match &node.kind {
            TreeNodeKind::Api { .. } => Some(node.path.clone()),
            _ => None,
        });
        if let Some(path) = maybe_api {
            let changed = self.current_api_path.as_ref() != Some(&path);
            self.load_api_file(&path);
            if changed {
                self.request_scroll = 0;
                self.response_scroll = 0;
                self.response_entry_idx = 0;
            }
        }
    }

    pub fn load_api_file(&mut self, path: &Path) {
        match fs::read_to_string(path) {
            Ok(content) => {
                let (method, url) = parse_hurl_summary_from_str(&content);
                self.current_api_path = Some(path.to_path_buf());
                self.current_api_content = content;
                self.current_api_method = method;
                self.current_api_url = url;
            }
            Err(err) => {
                self.set_toast(format!("读取文件失败: {err}"), ToastKind::Error);
            }
        }
    }

    pub fn reload_after_external_edit(&mut self, req: ExternalEditRequest) {
        match req {
            ExternalEditRequest::ApiFile(path) => {
                self.refresh_tree(Some(path.clone()));
                self.load_api_file(&path);
                self.set_toast("已从外部编辑器重新加载 API", ToastKind::Success);
            }
            ExternalEditRequest::ConfigFile(path) => {
                match AppConfig::load(Some(path), None, None) {
                    Ok(new_cfg) => {
                        self.sidebar_percent = new_cfg.sidebar_percent;
                        self.request_percent = new_cfg.request_percent;
                        self.resolved_theme = new_cfg.theme.resolve();
                        self.language = new_cfg.language;
                        self.density = new_cfg.density;
                        self.config = new_cfg;
                        self.refresh_tree(None);
                        self.set_toast(
                            t(
                                self.language,
                                "配置与自定义快捷键已热重载",
                                "Config & keybindings reloaded",
                            ),
                            ToastKind::Success,
                        );
                    }
                    Err(err) => {
                        self.set_toast(format!("重新加载配置失败: {err}"), ToastKind::Error);
                    }
                }
            }
        }
    }

    pub fn handle_key(&mut self, event: KeyEvent) {
        if self.modal.is_some() {
            self.handle_modal_key(event);
            return;
        }

        if self.inline_editor.is_some() {
            self.handle_editor_key(event);
            return;
        }

        if self.search_active {
            self.handle_search_key(event);
            return;
        }

        if event.code == KeyCode::Esc {
            if self.zoomed {
                self.zoomed = false;
                return;
            }
            if !self.search_query.is_empty() {
                self.search_query.clear();
                self.refresh_tree(None);
                self.set_toast("已清除搜索过滤", ToastKind::Info);
                return;
            }
        }

        if let Some(action) = self.config.keymap.lookup(event) {
            self.dispatch_action(action);
        }
    }

    fn handle_search_key(&mut self, event: KeyEvent) {
        match event.code {
            KeyCode::Esc => {
                self.search_active = false;
                self.search_query.clear();
                self.refresh_tree(None);
            }
            KeyCode::Enter => {
                self.search_active = false;
            }
            KeyCode::Backspace => {
                self.search_query.pop();
                self.refresh_tree(None);
            }
            KeyCode::Char(ch)
                if !event.modifiers.contains(KeyModifiers::CONTROL)
                    && !event.modifiers.contains(KeyModifiers::ALT) =>
            {
                self.search_query.push(ch);
                self.refresh_tree(None);
            }
            _ => {}
        }
    }

    fn handle_editor_key(&mut self, event: KeyEvent) {
        match (event.code, event.modifiers) {
            (KeyCode::Esc, _) => {
                let was_dirty = self
                    .inline_editor
                    .as_ref()
                    .map(|e| e.dirty)
                    .unwrap_or(false);
                self.inline_editor = None;
                if was_dirty {
                    self.set_toast(
                        "已退出编辑（未保存改动已放弃，Ctrl+S 可保存）",
                        ToastKind::Info,
                    );
                } else {
                    self.set_toast("已退出编辑模式", ToastKind::Info);
                }
            }
            (KeyCode::Char('s'), KeyModifiers::CONTROL) => {
                self.save_inline_editor();
            }
            (KeyCode::Char('r'), KeyModifiers::CONTROL) => {
                if self.save_inline_editor() {
                    self.inline_editor = None;
                    self.run_current_api();
                }
            }
            _ => {
                if let Some(editor) = self.inline_editor.as_mut() {
                    editor.handle_key(event);
                }
            }
        }
    }

    fn save_inline_editor(&mut self) -> bool {
        let Some(path) = self.current_api_path.clone() else {
            return false;
        };
        let Some(editor) = self.inline_editor.as_mut() else {
            return false;
        };
        let text = editor.to_text();
        match fs::write(&path, &text) {
            Ok(()) => {
                editor.dirty = false;
                let (method, url) = parse_hurl_summary_from_str(&text);
                self.current_api_content = text;
                self.current_api_method = method;
                self.current_api_url = url;
                self.refresh_tree(Some(path));
                self.set_toast("已保存 .hurl 文件", ToastKind::Success);
                true
            }
            Err(err) => {
                self.set_toast(format!("保存失败: {err}"), ToastKind::Error);
                false
            }
        }
    }

    fn handle_modal_key(&mut self, event: KeyEvent) {
        let Some(mut modal) = self.modal.take() else {
            return;
        };

        match &mut modal {
            Modal::Update { state, scroll } => match event.code {
                KeyCode::Esc => return,
                KeyCode::Enter => {
                    if matches!(state, UpdateState::Available { .. }) {
                        self.upgrade_rx = Some(update::spawn_upgrade());
                        *state = UpdateState::Upgrading;
                    }
                }
                KeyCode::Down | KeyCode::Char('j') => {
                    *scroll = scroll.saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *scroll = scroll.saturating_sub(1);
                }
                KeyCode::PageDown => {
                    *scroll = scroll.saturating_add(10);
                }
                KeyCode::PageUp => {
                    *scroll = scroll.saturating_sub(10);
                }
                _ => {}
            },
            Modal::Help { scroll } => match event.code {
                KeyCode::Esc | KeyCode::Char('q') | KeyCode::Char('?') => return,
                KeyCode::Down | KeyCode::Char('j') => {
                    *scroll = scroll.saturating_add(1);
                }
                KeyCode::Up | KeyCode::Char('k') => {
                    *scroll = scroll.saturating_sub(1);
                }
                KeyCode::PageDown => {
                    *scroll = scroll.saturating_add(10);
                }
                KeyCode::PageUp => {
                    *scroll = scroll.saturating_sub(10);
                }
                _ => {}
            },
            Modal::NewApi {
                target_dir,
                name,
                method_idx,
                url,
                active_field,
                ..
            } => match event.code {
                KeyCode::Esc => return,
                KeyCode::Tab | KeyCode::Down => {
                    *active_field = (*active_field + 1) % 3;
                }
                KeyCode::BackTab | KeyCode::Up => {
                    *active_field = (*active_field + 2) % 3;
                }
                KeyCode::Left if *active_field == 1 => {
                    *method_idx = (*method_idx + HTTP_METHODS.len() - 1) % HTTP_METHODS.len();
                }
                KeyCode::Right if *active_field == 1 => {
                    *method_idx = (*method_idx + 1) % HTTP_METHODS.len();
                }
                KeyCode::Enter => {
                    let method = HTTP_METHODS[*method_idx];
                    match create_api(target_dir, name, method, url) {
                        Ok(created) => {
                            self.collapsed_dirs.remove(target_dir);
                            self.refresh_tree(Some(created.clone()));
                            self.load_api_file(&created);
                            self.set_toast(
                                format!(
                                    "已新建 API: {}（按 e 编辑 / Enter 执行）",
                                    created.display()
                                ),
                                ToastKind::Success,
                            );
                            return;
                        }
                        Err(err) => {
                            self.set_toast(err.to_string(), ToastKind::Error);
                        }
                    }
                }
                KeyCode::Backspace => {
                    if *active_field == 0 {
                        name.pop();
                    } else if *active_field == 2 {
                        url.pop();
                    }
                }
                KeyCode::Char(ch)
                    if !event.modifiers.contains(KeyModifiers::CONTROL)
                        && !event.modifiers.contains(KeyModifiers::ALT) =>
                {
                    if *active_field == 0 {
                        name.push(ch);
                    } else if *active_field == 1 {
                        if ch == ' ' {
                            *method_idx = (*method_idx + 1) % HTTP_METHODS.len();
                        }
                    } else if *active_field == 2 {
                        url.push(ch);
                    }
                }
                _ => {}
            },
            Modal::NewGroup {
                parent_dir, name, ..
            } => match event.code {
                KeyCode::Esc => return,
                KeyCode::Enter => match create_group(parent_dir, name) {
                    Ok(created) => {
                        self.collapsed_dirs.remove(parent_dir);
                        self.refresh_tree(Some(created));
                        self.set_toast("已新建分组目录", ToastKind::Success);
                        return;
                    }
                    Err(err) => {
                        self.set_toast(err.to_string(), ToastKind::Error);
                    }
                },
                KeyCode::Backspace => {
                    name.pop();
                }
                KeyCode::Char(ch)
                    if !event.modifiers.contains(KeyModifiers::CONTROL)
                        && !event.modifiers.contains(KeyModifiers::ALT) =>
                {
                    name.push(ch);
                }
                _ => {}
            },
            Modal::Rename {
                target_path,
                is_api,
                name,
            } => match event.code {
                KeyCode::Esc => return,
                KeyCode::Enter => match rename_entry(target_path, name, *is_api) {
                    Ok(new_path) => {
                        if let Some(old_result) = self.results.remove(target_path) {
                            self.results.insert(new_path.clone(), old_result);
                        }
                        self.refresh_tree(Some(new_path));
                        self.set_toast("重命名成功", ToastKind::Success);
                        return;
                    }
                    Err(err) => {
                        self.set_toast(err.to_string(), ToastKind::Error);
                    }
                },
                KeyCode::Backspace => {
                    name.pop();
                }
                KeyCode::Char(ch)
                    if !event.modifiers.contains(KeyModifiers::CONTROL)
                        && !event.modifiers.contains(KeyModifiers::ALT) =>
                {
                    name.push(ch);
                }
                _ => {}
            },
            Modal::MoveApi {
                src_path,
                options,
                selected,
            } => match event.code {
                KeyCode::Esc => return,
                KeyCode::Down | KeyCode::Char('j') if !options.is_empty() => {
                    *selected = (*selected + 1) % options.len();
                }
                KeyCode::Up | KeyCode::Char('k') if !options.is_empty() => {
                    *selected = (*selected + options.len() - 1) % options.len();
                }
                KeyCode::Enter => {
                    if let Some(option) = options.get(*selected) {
                        match move_api_to_dir(src_path, &option.path) {
                            Ok(dest) => {
                                if let Some(old_result) = self.results.remove(src_path) {
                                    self.results.insert(dest.clone(), old_result);
                                }
                                self.collapsed_dirs.remove(&option.path);
                                self.refresh_tree(Some(dest));
                                self.set_toast(
                                    format!("已移动到 {}", option.label),
                                    ToastKind::Success,
                                );
                                return;
                            }
                            Err(err) => {
                                self.set_toast(err.to_string(), ToastKind::Error);
                            }
                        }
                    }
                }
                _ => {}
            },
            Modal::DeleteConfirm {
                target_path,
                is_dir,
                ..
            } => match event.code {
                KeyCode::Esc | KeyCode::Char('n') | KeyCode::Char('N') => return,
                KeyCode::Enter | KeyCode::Char('y') | KeyCode::Char('Y') => {
                    match delete_entry(target_path, *is_dir) {
                        Ok(()) => {
                            self.results.remove(target_path);
                            if self.current_api_path.as_ref() == Some(target_path) {
                                self.current_api_path = None;
                                self.current_api_content.clear();
                                self.current_api_method.clear();
                                self.current_api_url.clear();
                            }
                            self.refresh_tree(None);
                            self.set_toast("已删除", ToastKind::Success);
                            return;
                        }
                        Err(err) => {
                            self.set_toast(err.to_string(), ToastKind::Error);
                            return;
                        }
                    }
                }
                _ => {}
            },
            Modal::SelectEnv { options, selected } => match event.code {
                KeyCode::Esc => return,
                KeyCode::Down | KeyCode::Char('j') if !options.is_empty() => {
                    *selected = (*selected + 1) % options.len();
                }
                KeyCode::Up | KeyCode::Char('k') if !options.is_empty() => {
                    *selected = (*selected + options.len() - 1) % options.len();
                }
                KeyCode::Enter => {
                    if let Some(choice) = options.get(*selected).cloned() {
                        self.selected_env = choice.clone();
                        let env_path = choice.as_ref().map(|env| env.path.clone());
                        if let Err(err) = self
                            .config
                            .save_env_memory(&self.local_root, env_path.as_deref())
                        {
                            self.set_toast(
                                format!(
                                    "{}: {err}",
                                    t(
                                        self.language,
                                        "环境变量已切换，但写入记忆失败",
                                        "Env switched, but saving memory failed",
                                    )
                                ),
                                ToastKind::Error,
                            );
                            return;
                        }
                        match choice {
                            Some(env) => {
                                self.set_toast(
                                    format!(
                                        "{}: {}{}",
                                        t(self.language, "已切换环境变量", "Env file switched"),
                                        env.label,
                                        t(self.language, "（已记住）", " (remembered)")
                                    ),
                                    ToastKind::Success,
                                );
                            }
                            None => {
                                self.set_toast(
                                    t(
                                        self.language,
                                        "已关闭环境变量文件（已清除记忆）",
                                        "Env file cleared (memory removed)",
                                    ),
                                    ToastKind::Info,
                                );
                            }
                        }
                        return;
                    }
                }
                _ => {}
            },
            Modal::SelectTheme { selected, original } => {
                let presets = ThemePreset::all();
                match event.code {
                    KeyCode::Esc => {
                        self.resolved_theme = *original;
                        return;
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        *selected = (*selected + 1) % presets.len();
                        self.resolved_theme = presets[*selected];
                    }
                    KeyCode::Up | KeyCode::Char('k') => {
                        *selected = (*selected + presets.len() - 1) % presets.len();
                        self.resolved_theme = presets[*selected];
                    }
                    KeyCode::Enter => {
                        let chosen = presets[*selected];
                        self.resolved_theme = chosen;
                        match self.config.save_theme(chosen.to_mode()) {
                            Ok(()) => self.set_toast(
                                format!("已应用并保存主题色卡：{}", chosen.label()),
                                ToastKind::Success,
                            ),
                            Err(err) => self.set_toast(
                                format!("已切换主题（保存配置失败: {err}）"),
                                ToastKind::Info,
                            ),
                        }
                        return;
                    }
                    _ => {}
                }
            }
            Modal::Settings {
                selected,
                editing_global_dir,
            } => {
                const TOTAL_ITEMS: usize = 8;
                if let Some(buf) = editing_global_dir.as_mut() {
                    match event.code {
                        KeyCode::Esc => {
                            *editing_global_dir = None;
                        }
                        KeyCode::Enter => match self.config.save_global_dir(buf) {
                            Ok(new_dir) => {
                                *editing_global_dir = None;
                                self.refresh_tree(None);
                                self.set_toast(
                                    format!(
                                        "{}: {}",
                                        t(self.language, "全局目录已更新", "Global dir updated"),
                                        new_dir.display()
                                    ),
                                    ToastKind::Success,
                                );
                            }
                            Err(err) => {
                                self.set_toast(err.to_string(), ToastKind::Error);
                            }
                        },
                        KeyCode::Backspace => {
                            buf.pop();
                        }
                        KeyCode::Char('u') if event.modifiers.contains(KeyModifiers::CONTROL) => {
                            buf.clear();
                        }
                        KeyCode::Char(ch)
                            if !event.modifiers.contains(KeyModifiers::CONTROL)
                                && !event.modifiers.contains(KeyModifiers::ALT) =>
                        {
                            buf.push(ch);
                        }
                        _ => {}
                    }
                } else {
                    match event.code {
                        KeyCode::Esc | KeyCode::Char('q') => return,
                        KeyCode::Down | KeyCode::Char('j') => {
                            *selected = (*selected + 1) % TOTAL_ITEMS;
                        }
                        KeyCode::Up | KeyCode::Char('k') => {
                            *selected = (*selected + TOTAL_ITEMS - 1) % TOTAL_ITEMS;
                        }
                        KeyCode::Left | KeyCode::Char('h') => {
                            self.adjust_setting(*selected, -1);
                        }
                        KeyCode::Right | KeyCode::Char('l') | KeyCode::Char(' ') => {
                            self.adjust_setting(*selected, 1);
                        }
                        KeyCode::Enter => {
                            if *selected == 5 {
                                *editing_global_dir =
                                    Some(self.config.global_dir.to_string_lossy().to_string());
                            } else if *selected == 7 {
                                self.pending_external_edit = Some(ExternalEditRequest::ConfigFile(
                                    self.config.config_path.clone(),
                                ));
                                return;
                            } else {
                                self.adjust_setting(*selected, 1);
                            }
                        }
                        _ => {}
                    }
                }
            }
        }

        self.modal = Some(modal);
    }

    fn adjust_setting(&mut self, index: usize, delta: i32) {
        match index {
            0 => {
                self.language = self.language.toggle();
                let _ = self.config.save_language(self.language);
            }
            1 => {
                let presets = ThemePreset::all();
                let cur = presets
                    .iter()
                    .position(|p| *p == self.resolved_theme)
                    .unwrap_or(0);
                let next = if delta >= 0 {
                    (cur + 1) % presets.len()
                } else {
                    (cur + presets.len() - 1) % presets.len()
                };
                self.resolved_theme = presets[next];
                let _ = self.config.save_theme(self.resolved_theme.to_mode());
            }
            2 => {
                self.density = if delta >= 0 {
                    self.density.next()
                } else {
                    self.density.prev()
                };
                let _ = self.config.save_density(self.density);
            }
            3 => {
                if delta >= 0 {
                    self.sidebar_percent = (self.sidebar_percent + 2).min(60);
                } else {
                    self.sidebar_percent = self.sidebar_percent.saturating_sub(2).max(16);
                }
                let _ = self
                    .config
                    .save_layout(self.sidebar_percent, self.request_percent);
            }
            4 => {
                if delta >= 0 {
                    self.request_percent = (self.request_percent + 4).min(80);
                } else {
                    self.request_percent = self.request_percent.saturating_sub(4).max(20);
                }
                let _ = self
                    .config
                    .save_layout(self.sidebar_percent, self.request_percent);
            }
            6 => {
                self.set_toast(
                    t(
                        self.language,
                        "终端实际字号请用 ⌘+ / ⌘- / ⌘0 调整（TUI 内可用「界面密度」调节行距）",
                        "Use terminal ⌘+ / ⌘- / ⌘0 for font size (use Density here for spacing)",
                    ),
                    ToastKind::Info,
                );
            }
            _ => {}
        }
    }

    fn dispatch_action(&mut self, action: Action) {
        match action {
            Action::Quit => self.should_quit = true,
            Action::MoveDown => self.move_down(1),
            Action::MoveUp => self.move_up(1),
            Action::PageDown => self.move_down(12),
            Action::PageUp => self.move_up(12),
            Action::JumpTop => self.jump_top(),
            Action::JumpBottom => self.jump_bottom(),
            Action::MoveLeft => self.handle_left(),
            Action::MoveRight => self.handle_right(),
            Action::FocusNext => {
                self.focus = match self.focus {
                    FocusPane::Sidebar => FocusPane::Request,
                    FocusPane::Request => FocusPane::Response,
                    FocusPane::Response => FocusPane::Sidebar,
                };
            }
            Action::FocusPrev => {
                self.focus = match self.focus {
                    FocusPane::Sidebar => FocusPane::Response,
                    FocusPane::Request => FocusPane::Sidebar,
                    FocusPane::Response => FocusPane::Request,
                };
            }
            Action::Run => self.handle_run_or_toggle(),
            Action::NewApi => self.open_new_api_modal(),
            Action::NewGroup => self.open_new_group_modal(),
            Action::EditInline => self.enter_inline_editor(),
            Action::EditExternal => {
                if let Some(path) = self.current_api_path.clone() {
                    self.pending_external_edit = Some(ExternalEditRequest::ApiFile(path));
                } else {
                    self.set_toast("请先选中一个 API 文件", ToastKind::Info);
                }
            }
            Action::Rename => self.open_rename_modal(),
            Action::MoveItem => self.open_move_modal(),
            Action::Duplicate => self.duplicate_selected_api(),
            Action::CopyToOtherScope => self.copy_selected_to_other_scope(),
            Action::Delete => self.open_delete_modal(),
            Action::Search => {
                self.search_active = true;
                self.focus = FocusPane::Sidebar;
            }
            Action::CycleScope => {
                self.scope_filter = self.scope_filter.next();
                self.refresh_tree(None);
                self.set_toast(
                    format!(
                        "{}: {}",
                        t(self.language, "作用域视图", "Scope"),
                        self.scope_filter.label_in(self.language)
                    ),
                    ToastKind::Info,
                );
            }
            Action::SelectEnv => self.open_env_modal(),
            Action::Refresh => self.reload_workspace(),
            Action::CheckUpdate => self.open_update_modal(),
            Action::OpenHtmlReport => self.open_html_report(),
            Action::CopyOutput => self.copy_response_body(),
            Action::CopyCurl => self.copy_curl_command(),
            Action::ToggleZoom => {
                self.zoomed = !self.zoomed;
            }
            Action::SidebarShrink => {
                self.sidebar_percent = self.sidebar_percent.saturating_sub(2).max(16);
            }
            Action::SidebarGrow => {
                self.sidebar_percent = (self.sidebar_percent + 2).min(60);
            }
            Action::SplitUp => {
                self.request_percent = self.request_percent.saturating_sub(4).max(20);
            }
            Action::SplitDown => {
                self.request_percent = (self.request_percent + 4).min(80);
            }
            Action::TabBody => {
                self.response_tab = ResponseTab::Body;
                self.response_scroll = 0;
                self.focus = FocusPane::Response;
            }
            Action::TabHeaders => {
                self.response_tab = ResponseTab::Headers;
                self.response_scroll = 0;
                self.focus = FocusPane::Response;
            }
            Action::TabAsserts => {
                self.response_tab = ResponseTab::Asserts;
                self.response_scroll = 0;
                self.focus = FocusPane::Response;
            }
            Action::TabRaw => {
                self.response_tab = ResponseTab::Raw;
                self.response_scroll = 0;
                self.focus = FocusPane::Response;
            }
            Action::PrevEntry => {
                if self.response_entry_idx > 0 {
                    self.response_entry_idx -= 1;
                    self.response_scroll = 0;
                }
            }
            Action::NextEntry => {
                if let Some(res) = self.current_result() {
                    if self.response_entry_idx + 1 < res.entries.len() {
                        self.response_entry_idx += 1;
                        self.response_scroll = 0;
                    }
                }
            }
            Action::ToggleTheme => {
                let presets = ThemePreset::all();
                let selected = presets
                    .iter()
                    .position(|p| *p == self.resolved_theme)
                    .unwrap_or(0);
                self.modal = Some(Modal::SelectTheme {
                    selected,
                    original: self.resolved_theme,
                });
            }
            Action::OpenSettings => {
                self.modal = Some(Modal::Settings {
                    selected: 0,
                    editing_global_dir: None,
                });
            }
            Action::OpenConfig => {
                self.pending_external_edit = Some(ExternalEditRequest::ConfigFile(
                    self.config.config_path.clone(),
                ));
            }
            Action::Help => {
                self.modal = Some(Modal::Help { scroll: 0 });
            }
        }
    }

    fn move_down(&mut self, step: usize) {
        match self.focus {
            FocusPane::Sidebar => {
                if !self.nodes.is_empty() {
                    self.selected_idx = (self.selected_idx + step).min(self.nodes.len() - 1);
                    self.sync_selected_api();
                }
            }
            FocusPane::Request => {
                self.request_scroll = self.request_scroll.saturating_add(step as u16);
            }
            FocusPane::Response => {
                self.response_scroll = self.response_scroll.saturating_add(step as u16);
            }
        }
    }

    fn move_up(&mut self, step: usize) {
        match self.focus {
            FocusPane::Sidebar => {
                self.selected_idx = self.selected_idx.saturating_sub(step);
                self.sync_selected_api();
            }
            FocusPane::Request => {
                self.request_scroll = self.request_scroll.saturating_sub(step as u16);
            }
            FocusPane::Response => {
                self.response_scroll = self.response_scroll.saturating_sub(step as u16);
            }
        }
    }

    fn jump_top(&mut self) {
        match self.focus {
            FocusPane::Sidebar => {
                self.selected_idx = 0;
                self.sync_selected_api();
            }
            FocusPane::Request => self.request_scroll = 0,
            FocusPane::Response => self.response_scroll = 0,
        }
    }

    fn jump_bottom(&mut self) {
        match self.focus {
            FocusPane::Sidebar => {
                if !self.nodes.is_empty() {
                    self.selected_idx = self.nodes.len() - 1;
                    self.sync_selected_api();
                }
            }
            FocusPane::Request => {
                let total = self.current_api_content.lines().count() as u16;
                self.request_scroll = total.saturating_sub(8);
            }
            FocusPane::Response => {
                self.response_scroll = self.response_scroll.saturating_add(500);
            }
        }
    }

    fn handle_left(&mut self) {
        match self.focus {
            FocusPane::Sidebar => {
                if let Some(node) = self.selected_node().cloned() {
                    match node.kind {
                        TreeNodeKind::ScopeHeader | TreeNodeKind::Group => {
                            if !self.collapsed_dirs.contains(&node.path) {
                                self.collapsed_dirs.insert(node.path.clone());
                                self.refresh_tree(Some(node.path));
                            }
                        }
                        TreeNodeKind::Api { .. } => {
                            if let Some(parent) = node.path.parent() {
                                if let Some(pos) = self.nodes.iter().position(|n| n.path == parent)
                                {
                                    self.selected_idx = pos;
                                }
                            }
                        }
                    }
                }
            }
            FocusPane::Request | FocusPane::Response => {
                self.focus = FocusPane::Sidebar;
            }
        }
    }

    fn handle_right(&mut self) {
        match self.focus {
            FocusPane::Sidebar => {
                if let Some(node) = self.selected_node().cloned() {
                    match node.kind {
                        TreeNodeKind::ScopeHeader | TreeNodeKind::Group => {
                            if self.collapsed_dirs.remove(&node.path) {
                                self.refresh_tree(Some(node.path));
                            }
                        }
                        TreeNodeKind::Api { .. } => {
                            self.focus = FocusPane::Request;
                        }
                    }
                }
            }
            FocusPane::Request => {
                self.focus = FocusPane::Response;
            }
            FocusPane::Response => {}
        }
    }

    fn handle_run_or_toggle(&mut self) {
        if self.focus == FocusPane::Sidebar {
            if let Some(node) = self.selected_node().cloned() {
                if matches!(node.kind, TreeNodeKind::ScopeHeader | TreeNodeKind::Group) {
                    if self.collapsed_dirs.contains(&node.path) {
                        self.collapsed_dirs.remove(&node.path);
                    } else {
                        self.collapsed_dirs.insert(node.path.clone());
                    }
                    self.refresh_tree(Some(node.path));
                    return;
                }
            }
        }
        self.run_current_api();
    }

    pub fn run_current_api(&mut self) {
        let Some(api_path) = self.current_api_path.clone() else {
            self.set_toast("请先选中一个 .hurl API 文件", ToastKind::Info);
            return;
        };
        if self.running_paths.contains(&api_path) {
            self.set_toast("该接口正在执行中…", ToastKind::Info);
            return;
        }

        self.running_paths.insert(api_path.clone());
        self.set_toast("正在后台执行 hurl…", ToastKind::Info);

        let hurl_bin = self.config.hurl_bin.clone();
        let env_path = self.selected_env.as_ref().map(|e| e.path.clone());
        let tx = self.run_tx.clone();

        thread::spawn(move || {
            let result = execute_hurl(&hurl_bin, &api_path, env_path.as_deref());
            let _ = tx.send(result);
        });
    }

    fn target_dir_and_scope(&self) -> (PathBuf, Scope) {
        if let Some(node) = self.selected_node() {
            match node.kind {
                TreeNodeKind::ScopeHeader | TreeNodeKind::Group => (node.path.clone(), node.scope),
                TreeNodeKind::Api { .. } => {
                    let dir = node
                        .path
                        .parent()
                        .map(Path::to_path_buf)
                        .unwrap_or_else(|| self.scope_root(node.scope));
                    (dir, node.scope)
                }
            }
        } else {
            (self.local_root.clone(), Scope::Local)
        }
    }

    fn scope_root(&self, scope: Scope) -> PathBuf {
        match scope {
            Scope::Local => self.local_root.clone(),
            Scope::Global => self.config.global_dir.clone(),
        }
    }

    fn open_new_api_modal(&mut self) {
        let (target_dir, target_scope) = self.target_dir_and_scope();
        self.modal = Some(Modal::NewApi {
            target_dir,
            target_scope,
            name: String::new(),
            method_idx: 0,
            url: "http://localhost:8080/api/".to_string(),
            active_field: 0,
        });
    }

    fn open_new_group_modal(&mut self) {
        let (parent_dir, parent_scope) = self.target_dir_and_scope();
        self.modal = Some(Modal::NewGroup {
            parent_dir,
            parent_scope,
            name: String::new(),
        });
    }

    fn enter_inline_editor(&mut self) {
        if self.current_api_path.is_none() {
            self.set_toast("请先选中一个 API 文件", ToastKind::Info);
            return;
        }
        self.inline_editor = Some(TextEditor::from_text(&self.current_api_content));
        self.focus = FocusPane::Request;
        self.set_toast(
            "已进入编辑模式：Ctrl+S 保存 · Ctrl+R 保存并执行 · Esc 退出",
            ToastKind::Info,
        );
    }

    fn open_rename_modal(&mut self) {
        let Some(node) = self.selected_node().cloned() else {
            return;
        };
        if matches!(node.kind, TreeNodeKind::ScopeHeader) {
            self.set_toast("顶层作用域不可重命名", ToastKind::Info);
            return;
        }
        let is_api = matches!(node.kind, TreeNodeKind::Api { .. });
        self.modal = Some(Modal::Rename {
            target_path: node.path,
            is_api,
            name: node.name,
        });
    }

    fn open_move_modal(&mut self) {
        let Some(node) = self.selected_node().cloned() else {
            return;
        };
        if !matches!(node.kind, TreeNodeKind::Api { .. }) {
            self.set_toast("仅支持移动 API 文件（.hurl）", ToastKind::Info);
            return;
        }
        let options = list_group_options(&self.local_root, &self.config.global_dir);
        let parent = node.path.parent().map(Path::to_path_buf);
        let selected = parent
            .and_then(|p| options.iter().position(|opt| opt.path == p))
            .unwrap_or(0);
        self.modal = Some(Modal::MoveApi {
            src_path: node.path,
            options,
            selected,
        });
    }

    fn duplicate_selected_api(&mut self) {
        let Some(node) = self.selected_node().cloned() else {
            return;
        };
        if !matches!(node.kind, TreeNodeKind::Api { .. }) {
            self.set_toast("请选中一个 API 文件进行复制", ToastKind::Info);
            return;
        }
        match duplicate_api(&node.path) {
            Ok(copied) => {
                self.refresh_tree(Some(copied));
                self.set_toast("已复制 API", ToastKind::Success);
            }
            Err(err) => self.set_toast(err.to_string(), ToastKind::Error),
        }
    }

    fn copy_selected_to_other_scope(&mut self) {
        let Some(node) = self.selected_node().cloned() else {
            return;
        };
        if !matches!(node.kind, TreeNodeKind::Api { .. }) {
            self.set_toast("请选中一个 API 文件进行跨作用域复制", ToastKind::Info);
            return;
        }
        let dest_scope = node.scope.other();
        let dest_dir = self.scope_root(dest_scope);
        match copy_api_to_dir(&node.path, &dest_dir) {
            Ok(copied) => {
                self.refresh_tree(Some(copied));
                self.set_toast(
                    format!("已复制到 [{}]", dest_scope.title()),
                    ToastKind::Success,
                );
            }
            Err(err) => self.set_toast(err.to_string(), ToastKind::Error),
        }
    }

    fn open_delete_modal(&mut self) {
        let Some(node) = self.selected_node().cloned() else {
            return;
        };
        if matches!(node.kind, TreeNodeKind::ScopeHeader) {
            self.set_toast("顶层作用域不可删除", ToastKind::Info);
            return;
        }
        let is_dir = matches!(node.kind, TreeNodeKind::Group);
        let label = if is_dir {
            format!("分组「{}」及其内所有文件", node.name)
        } else {
            format!("API「{}.hurl」", node.name)
        };
        self.modal = Some(Modal::DeleteConfirm {
            target_path: node.path,
            label,
            is_dir,
        });
    }

    fn open_update_modal(&mut self) {
        self.update_status_rx = Some(update::spawn_full_check());
        self.modal = Some(Modal::Update {
            state: UpdateState::Checking,
            scroll: 0,
        });
    }

    fn open_env_modal(&mut self) {
        let found = list_env_options(&self.local_root, &self.config.global_dir);
        let mut options = vec![None];
        options.extend(found.into_iter().map(Some));
        let selected = self
            .selected_env
            .as_ref()
            .and_then(|cur| {
                options
                    .iter()
                    .position(|opt| opt.as_ref().map(|e| &e.path) == Some(&cur.path))
            })
            .unwrap_or(0);
        self.modal = Some(Modal::SelectEnv { options, selected });
    }

    fn open_html_report(&mut self) {
        let Some(api_path) = self.current_api_path.clone() else {
            self.set_toast("请先选中一个 API 文件", ToastKind::Info);
            return;
        };
        let env_path = self.selected_env.as_ref().map(|e| e.path.clone());
        match generate_and_open_html_report(&self.config.hurl_bin, &api_path, env_path.as_deref()) {
            Ok(path) => {
                self.set_toast(
                    format!("已生成并打开 HTML 验收报告: {}", path.display()),
                    ToastKind::Success,
                );
            }
            Err(err) => self.set_toast(err.to_string(), ToastKind::Error),
        }
    }

    fn copy_response_body(&mut self) {
        let Some(res) = self.current_result() else {
            self.set_toast("当前接口还没有执行结果", ToastKind::Info);
            return;
        };
        let entry = res
            .entries
            .get(self.response_entry_idx)
            .or_else(|| res.entries.last());
        let text = match entry {
            Some(e) if !e.response_body_pretty.is_empty() => e.response_body_pretty.clone(),
            _ => res.raw_stderr.clone(),
        };
        match copy_to_clipboard(&text) {
            Ok(()) => self.set_toast("已复制响应内容到剪贴板", ToastKind::Success),
            Err(err) => self.set_toast(err.to_string(), ToastKind::Error),
        }
    }

    fn copy_curl_command(&mut self) {
        let Some(res) = self.current_result() else {
            self.set_toast("请先执行一次接口再复制 cURL", ToastKind::Info);
            return;
        };
        let entry = res
            .entries
            .get(self.response_entry_idx)
            .or_else(|| res.entries.last());
        let Some(curl) = entry.map(|e| e.curl_cmd.clone()).filter(|s| !s.is_empty()) else {
            self.set_toast("当前结果中无可用 cURL 命令", ToastKind::Info);
            return;
        };
        match copy_to_clipboard(&curl) {
            Ok(()) => self.set_toast("已复制 cURL 命令到剪贴板", ToastKind::Success),
            Err(err) => self.set_toast(err.to_string(), ToastKind::Error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_dir(tag: &str) -> PathBuf {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("hurt-app-test-{tag}-{nanos}"));
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn reload_workspace_syncs_new_and_removed_files() {
        let base = temp_dir("reload");
        let local = base.join("local");
        let global = base.join("global");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&global).unwrap();

        let mut config =
            AppConfig::load(Some(base.join("config.toml")), Some(global.clone()), None).unwrap();
        // 测试中不触发联网检查
        config.check_updates = false;

        let mut app = App::new(config, local.clone()).with_overrides(Some(global.clone()), None);
        assert_eq!(app.api_counts(), (0, 0));

        fs::write(local.join("a.hurl"), "GET http://localhost/a\nHTTP 200\n").unwrap();
        fs::write(global.join("b.hurl"), "GET http://localhost/b\nHTTP 200\n").unwrap();

        app.reload_workspace();
        assert_eq!(app.api_counts(), (1, 1));
        assert!(app.toast.is_some());

        fs::remove_file(global.join("b.hurl")).unwrap();
        app.reload_workspace();
        assert_eq!(app.api_counts(), (1, 0));

        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn restores_remembered_env_on_startup() {
        let base = temp_dir("envmem");
        let local = base.join("local");
        let global = base.join("global");
        fs::create_dir_all(&local).unwrap();
        fs::create_dir_all(&global).unwrap();
        let env_file = local.join("local.env");
        fs::write(&env_file, "base_url=http://localhost\n").unwrap();

        let mut config =
            AppConfig::load(Some(base.join("config.toml")), Some(global.clone()), None).unwrap();
        config.check_updates = false;
        config.save_env_memory(&local, Some(&env_file)).unwrap();

        let app = App::new(config, local.clone()).with_overrides(Some(global), None);
        let selected = app.selected_env.expect("应恢复记忆的环境变量文件");
        assert_eq!(selected.path, env_file);

        let _ = fs::remove_dir_all(&base);
    }
}
