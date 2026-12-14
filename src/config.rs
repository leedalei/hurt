use crate::i18n::{Language, UiDensity};
use crate::theme::ThemeMode;
use anyhow::{Context, Result};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Action {
    Quit,
    MoveDown,
    MoveUp,
    MoveLeft,
    MoveRight,
    PageDown,
    PageUp,
    JumpTop,
    JumpBottom,
    FocusNext,
    FocusPrev,
    Run,
    NewApi,
    NewGroup,
    EditInline,
    EditExternal,
    Rename,
    MoveItem,
    Duplicate,
    CopyToOtherScope,
    Delete,
    Search,
    CycleScope,
    SelectEnv,
    Refresh,
    OpenHtmlReport,
    CopyOutput,
    CopyCurl,
    ToggleZoom,
    SidebarShrink,
    SidebarGrow,
    SplitUp,
    SplitDown,
    TabBody,
    TabHeaders,
    TabAsserts,
    TabRaw,
    PrevEntry,
    NextEntry,
    ToggleTheme,
    OpenSettings,
    OpenConfig,
    CheckUpdate,
    Help,
}

impl Action {
    pub fn key_name(self) -> &'static str {
        match self {
            Action::Quit => "quit",
            Action::MoveDown => "move_down",
            Action::MoveUp => "move_up",
            Action::MoveLeft => "move_left",
            Action::MoveRight => "move_right",
            Action::PageDown => "page_down",
            Action::PageUp => "page_up",
            Action::JumpTop => "jump_top",
            Action::JumpBottom => "jump_bottom",
            Action::FocusNext => "focus_next",
            Action::FocusPrev => "focus_prev",
            Action::Run => "run",
            Action::NewApi => "new_api",
            Action::NewGroup => "new_group",
            Action::EditInline => "edit_inline",
            Action::EditExternal => "edit_external",
            Action::Rename => "rename",
            Action::MoveItem => "move_item",
            Action::Duplicate => "duplicate",
            Action::CopyToOtherScope => "copy_to_other_scope",
            Action::Delete => "delete",
            Action::Search => "search",
            Action::CycleScope => "cycle_scope",
            Action::SelectEnv => "select_env",
            Action::Refresh => "refresh",
            Action::OpenHtmlReport => "open_html_report",
            Action::CopyOutput => "copy_output",
            Action::CopyCurl => "copy_curl",
            Action::ToggleZoom => "toggle_zoom",
            Action::SidebarShrink => "sidebar_shrink",
            Action::SidebarGrow => "sidebar_grow",
            Action::SplitUp => "split_up",
            Action::SplitDown => "split_down",
            Action::TabBody => "tab_body",
            Action::TabHeaders => "tab_headers",
            Action::TabAsserts => "tab_asserts",
            Action::TabRaw => "tab_raw",
            Action::PrevEntry => "prev_entry",
            Action::NextEntry => "next_entry",
            Action::ToggleTheme => "toggle_theme",
            Action::OpenSettings => "open_settings",
            Action::OpenConfig => "open_config",
            Action::CheckUpdate => "check_update",
            Action::Help => "help",
        }
    }

    pub fn label_in(self, lang: Language) -> &'static str {
        if lang.is_en() {
            return match self {
                Action::Quit => "Quit",
                Action::MoveDown => "Move down / Scroll down",
                Action::MoveUp => "Move up / Scroll up",
                Action::MoveLeft => "Collapse group / Focus left pane",
                Action::MoveRight => "Expand group / Focus right pane",
                Action::PageDown => "Scroll half page down",
                Action::PageUp => "Scroll half page up",
                Action::JumpTop => "Jump to top",
                Action::JumpBottom => "Jump to bottom",
                Action::FocusNext => "Focus next pane",
                Action::FocusPrev => "Focus previous pane",
                Action::Run => "Run selected .hurl request",
                Action::NewApi => "New API (.hurl file)",
                Action::NewGroup => "New group folder",
                Action::EditInline => "Edit source inline",
                Action::EditExternal => "Open in external $EDITOR",
                Action::Rename => "Rename selected API or group",
                Action::MoveItem => "Move API to another group / scope",
                Action::Duplicate => "Duplicate selected API",
                Action::CopyToOtherScope => "Copy to other scope (Local <-> Global)",
                Action::Delete => "Delete selected API or group",
                Action::Search => "Fuzzy search filter",
                Action::CycleScope => "Cycle scope filter (All / Local / Global)",
                Action::SelectEnv => "Select environment file (.env)",
                Action::Refresh => "Refresh: reload config, list & global info",
                Action::OpenHtmlReport => "Generate & open HTML report",
                Action::CopyOutput => "Copy response body",
                Action::CopyCurl => "Copy equivalent cURL command",
                Action::ToggleZoom => "Toggle pane zoom",
                Action::SidebarShrink => "Shrink sidebar width",
                Action::SidebarGrow => "Grow sidebar width",
                Action::SplitUp => "Increase response pane height",
                Action::SplitDown => "Increase request pane height",
                Action::TabBody => "Switch response tab: Body",
                Action::TabHeaders => "Switch response tab: Headers",
                Action::TabAsserts => "Switch response tab: Asserts / Captures",
                Action::TabRaw => "Switch response tab: Raw logs",
                Action::PrevEntry => "Multi-step: previous entry",
                Action::NextEntry => "Multi-step: next entry",
                Action::ToggleTheme => "Select theme preset (6 Light/Dark)",
                Action::OpenSettings => "Open Settings (Language / Theme / Density)",
                Action::OpenConfig => "Edit config.toml & hot-reload",
                Action::CheckUpdate => "Check for updates / upgrade in place",
                Action::Help => "Toggle keybinding help",
            };
        }
        match self {
            Action::Quit => "退出程序",
            Action::MoveDown => "向下移动 / 向下滚动",
            Action::MoveUp => "向上移动 / 向上滚动",
            Action::MoveLeft => "折叠分组 / 切到左侧面板",
            Action::MoveRight => "展开分组 / 切到右侧面板",
            Action::PageDown => "向下半页翻滚",
            Action::PageUp => "向上半页翻滚",
            Action::JumpTop => "跳到顶部",
            Action::JumpBottom => "跳到底部",
            Action::FocusNext => "切换到下一个面板",
            Action::FocusPrev => "切换到上一个面板",
            Action::Run => "执行当前 .hurl 请求",
            Action::NewApi => "新建 API（.hurl 文件）",
            Action::NewGroup => "新建分组目录",
            Action::EditInline => "内置编辑器修改源码",
            Action::EditExternal => "使用外部编辑器（$EDITOR）打开",
            Action::Rename => "重命名当前 API 或分组",
            Action::MoveItem => "移动 API 到其他分组/作用域",
            Action::Duplicate => "复制当前 API",
            Action::CopyToOtherScope => "一键复制到另一作用域（当前 ↔ 全局）",
            Action::Delete => "删除当前 API 或分组",
            Action::Search => "模糊搜索过滤列表",
            Action::CycleScope => "切换作用域视图（全部/当前/全局）",
            Action::SelectEnv => "选择环境变量文件（.env）",
            Action::Refresh => "刷新：重载配置、列表与全局信息",
            Action::OpenHtmlReport => "生成并在浏览器打开 HTML 验收报告",
            Action::CopyOutput => "复制当前响应体到剪贴板",
            Action::CopyCurl => "复制对应的 cURL 命令到剪贴板",
            Action::ToggleZoom => "全屏放大/还原当前焦点面板",
            Action::SidebarShrink => "调窄左侧栏",
            Action::SidebarGrow => "调宽左侧栏",
            Action::SplitUp => "增大右侧下方面板高度",
            Action::SplitDown => "增大右侧上方面板高度",
            Action::TabBody => "响应区切到 Body 标签",
            Action::TabHeaders => "响应区切到 Headers 标签",
            Action::TabAsserts => "响应区切到 Asserts / Captures 标签",
            Action::TabRaw => "响应区切到 Raw 日志标签",
            Action::PrevEntry => "多步请求：查看上一步响应",
            Action::NextEntry => "多步请求：查看下一步响应",
            Action::ToggleTheme => "选择主题色卡（实时预览 6 套 Light/Dark）",
            Action::OpenSettings => "打开设置（中英文 / 主题 / 排版密度）",
            Action::OpenConfig => "编辑 config.toml 并热重载",
            Action::CheckUpdate => "检查更新并一键升级",
            Action::Help => "打开/关闭快捷键帮助",
        }
    }

    pub fn group_in(self, lang: Language) -> &'static str {
        match self {
            Action::MoveDown
            | Action::MoveUp
            | Action::MoveLeft
            | Action::MoveRight
            | Action::PageDown
            | Action::PageUp
            | Action::JumpTop
            | Action::JumpBottom
            | Action::FocusNext
            | Action::FocusPrev => {
                if lang.is_en() {
                    "Navigation & Focus"
                } else {
                    "导航与焦点（类 Vim / Lazygit）"
                }
            }
            Action::Run
            | Action::SelectEnv
            | Action::OpenHtmlReport
            | Action::CopyOutput
            | Action::CopyCurl
            | Action::TabBody
            | Action::TabHeaders
            | Action::TabAsserts
            | Action::TabRaw
            | Action::PrevEntry
            | Action::NextEntry => {
                if lang.is_en() {
                    "Execution & Response"
                } else {
                    "执行与响应查看"
                }
            }
            Action::NewApi
            | Action::NewGroup
            | Action::EditInline
            | Action::EditExternal
            | Action::Rename
            | Action::MoveItem
            | Action::Duplicate
            | Action::CopyToOtherScope
            | Action::Delete
            | Action::Search
            | Action::CycleScope
            | Action::Refresh => {
                if lang.is_en() {
                    "API & Groups"
                } else {
                    "API 与分组管理"
                }
            }
            Action::ToggleZoom
            | Action::SidebarShrink
            | Action::SidebarGrow
            | Action::SplitUp
            | Action::SplitDown
            | Action::ToggleTheme
            | Action::OpenSettings
            | Action::OpenConfig
            | Action::CheckUpdate
            | Action::Help
            | Action::Quit => {
                if lang.is_en() {
                    "Layout & System"
                } else {
                    "布局与系统"
                }
            }
        }
    }

    pub fn all() -> &'static [Action] {
        use Action::*;
        &[
            MoveDown,
            MoveUp,
            MoveLeft,
            MoveRight,
            PageDown,
            PageUp,
            JumpTop,
            JumpBottom,
            FocusNext,
            FocusPrev,
            Run,
            SelectEnv,
            OpenHtmlReport,
            CopyOutput,
            CopyCurl,
            TabBody,
            TabHeaders,
            TabAsserts,
            TabRaw,
            PrevEntry,
            NextEntry,
            NewApi,
            NewGroup,
            EditInline,
            EditExternal,
            Rename,
            MoveItem,
            Duplicate,
            CopyToOtherScope,
            Delete,
            Search,
            CycleScope,
            Refresh,
            ToggleZoom,
            SidebarShrink,
            SidebarGrow,
            SplitUp,
            SplitDown,
            ToggleTheme,
            OpenSettings,
            OpenConfig,
            CheckUpdate,
            Help,
            Quit,
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct KeyCombo {
    pub code: KeyCode,
    pub modifiers: KeyModifiers,
}

impl KeyCombo {
    pub fn from_event(event: KeyEvent) -> Self {
        let mut modifiers = event.modifiers;
        if matches!(event.code, KeyCode::Char(_)) {
            modifiers.remove(KeyModifiers::SHIFT);
        }
        Self {
            code: event.code,
            modifiers,
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return None;
        }
        if trimmed == "+" {
            return Some(Self {
                code: KeyCode::Char('+'),
                modifiers: KeyModifiers::NONE,
            });
        }

        let parts: Vec<&str> = trimmed.split('+').collect();
        let mut modifiers = KeyModifiers::NONE;
        let key_part = if parts.len() > 1 {
            for modifier in &parts[..parts.len() - 1] {
                match modifier.trim().to_ascii_lowercase().as_str() {
                    "ctrl" | "control" | "c" => modifiers |= KeyModifiers::CONTROL,
                    "alt" | "opt" | "option" | "m" => modifiers |= KeyModifiers::ALT,
                    "shift" | "s" => modifiers |= KeyModifiers::SHIFT,
                    _ => return None,
                }
            }
            parts[parts.len() - 1].trim()
        } else {
            trimmed
        };

        let code = match key_part.to_ascii_lowercase().as_str() {
            "enter" | "return" | "cr" => KeyCode::Enter,
            "esc" | "escape" => KeyCode::Esc,
            "tab" => {
                if modifiers.contains(KeyModifiers::SHIFT) {
                    modifiers.remove(KeyModifiers::SHIFT);
                    KeyCode::BackTab
                } else {
                    KeyCode::Tab
                }
            }
            "backtab" => {
                modifiers.remove(KeyModifiers::SHIFT);
                KeyCode::BackTab
            }
            "space" => KeyCode::Char(' '),
            "backspace" | "bs" => KeyCode::Backspace,
            "delete" | "del" => KeyCode::Delete,
            "up" => KeyCode::Up,
            "down" => KeyCode::Down,
            "left" => KeyCode::Left,
            "right" => KeyCode::Right,
            "home" => KeyCode::Home,
            "end" => KeyCode::End,
            "pageup" | "pgup" => KeyCode::PageUp,
            "pagedown" | "pgdn" => KeyCode::PageDown,
            "plus" => KeyCode::Char('+'),
            "minus" => KeyCode::Char('-'),
            lower if lower.starts_with('f') && lower.len() <= 3 => {
                if let Ok(num) = lower[1..].parse::<u8>() {
                    KeyCode::F(num)
                } else {
                    return None;
                }
            }
            _ => {
                let mut chars = key_part.chars();
                let ch = chars.next()?;
                if chars.next().is_some() {
                    return None;
                }
                let final_ch = if modifiers.contains(KeyModifiers::SHIFT) {
                    modifiers.remove(KeyModifiers::SHIFT);
                    ch.to_ascii_uppercase()
                } else {
                    ch
                };
                KeyCode::Char(final_ch)
            }
        };

        Some(Self { code, modifiers })
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawConfig {
    #[serde(default)]
    pub language: Language,
    #[serde(default)]
    pub density: UiDensity,
    #[serde(default)]
    pub theme: ThemeMode,
    #[serde(default = "default_global_dir_string")]
    pub global_dir: String,
    #[serde(default = "default_hurl_bin")]
    pub hurl_bin: String,
    #[serde(default = "default_check_updates")]
    pub check_updates: bool,
    #[serde(default)]
    pub editor: Option<String>,
    #[serde(default = "default_sidebar_percent")]
    pub sidebar_percent: u16,
    #[serde(default = "default_request_percent")]
    pub request_percent: u16,
    #[serde(default = "default_keybinding_map")]
    pub keybindings: HashMap<String, Vec<String>>,
    /// 工作目录 -> 上次选中的环境变量文件路径
    #[serde(default)]
    pub env_memory: HashMap<String, String>,
}

fn default_global_dir_string() -> String {
    default_config_dir()
        .join("global")
        .to_string_lossy()
        .to_string()
}

fn default_hurl_bin() -> String {
    "hurl".to_string()
}

fn default_check_updates() -> bool {
    true
}

fn default_sidebar_percent() -> u16 {
    28
}

fn default_request_percent() -> u16 {
    46
}

pub fn default_keybinding_map() -> HashMap<String, Vec<String>> {
    let pairs: &[(&str, &[&str])] = &[
        ("quit", &["q", "ctrl+c"]),
        ("move_down", &["j", "down"]),
        ("move_up", &["k", "up"]),
        ("move_left", &["h", "left"]),
        ("move_right", &["l", "right"]),
        ("page_down", &["ctrl+d", "pagedown"]),
        ("page_up", &["ctrl+u", "pageup"]),
        ("jump_top", &["g", "home"]),
        ("jump_bottom", &["G", "end"]),
        ("focus_next", &["tab"]),
        ("focus_prev", &["shift+tab", "backtab"]),
        ("run", &["enter", "ctrl+r", "f5"]),
        ("new_api", &["n"]),
        ("new_group", &["N"]),
        ("edit_inline", &["e", "i"]),
        ("edit_external", &["E"]),
        ("rename", &["r"]),
        ("move_item", &["m"]),
        ("duplicate", &["y"]),
        ("copy_to_other_scope", &["P"]),
        ("delete", &["d", "delete"]),
        ("search", &["/"]),
        ("cycle_scope", &["S"]),
        ("select_env", &["v"]),
        ("refresh", &["R"]),
        ("open_html_report", &["H"]),
        ("copy_output", &["c"]),
        ("copy_curl", &["C"]),
        ("toggle_zoom", &["f", "z"]),
        ("sidebar_shrink", &["["]),
        ("sidebar_grow", &["]"]),
        ("split_up", &["-"]),
        ("split_down", &["+", "="]),
        ("tab_body", &["1"]),
        ("tab_headers", &["2"]),
        ("tab_asserts", &["3"]),
        ("tab_raw", &["4"]),
        ("prev_entry", &["<", ","]),
        ("next_entry", &[">", "."]),
        ("toggle_theme", &["T"]),
        ("open_settings", &["s", "ctrl+,"]),
        ("open_config", &["K"]),
        ("check_update", &["U"]),
        ("help", &["?"]),
    ];

    pairs
        .iter()
        .map(|(k, v)| {
            (
                (*k).to_string(),
                v.iter().map(|s| (*s).to_string()).collect(),
            )
        })
        .collect()
}

impl Default for RawConfig {
    fn default() -> Self {
        Self {
            language: Language::Zh,
            density: UiDensity::Normal,
            theme: ThemeMode::Auto,
            global_dir: default_global_dir_string(),
            hurl_bin: default_hurl_bin(),
            check_updates: default_check_updates(),
            editor: None,
            sidebar_percent: default_sidebar_percent(),
            request_percent: default_request_percent(),
            keybindings: default_keybinding_map(),
            env_memory: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Keymap {
    combo_to_action: HashMap<KeyCombo, Action>,
    action_to_labels: HashMap<Action, Vec<String>>,
}

impl Keymap {
    pub fn from_raw(overrides: &HashMap<String, Vec<String>>) -> Self {
        let mut merged = default_keybinding_map();
        for (name, keys) in overrides {
            merged.insert(name.clone(), keys.clone());
        }

        let mut combo_to_action = HashMap::new();
        let mut action_to_labels = HashMap::new();

        for action in Action::all() {
            let keys = merged.get(action.key_name()).cloned().unwrap_or_default();
            for raw_key in &keys {
                if let Some(combo) = KeyCombo::parse(raw_key) {
                    combo_to_action.insert(combo, *action);
                }
            }
            action_to_labels.insert(*action, keys);
        }

        Self {
            combo_to_action,
            action_to_labels,
        }
    }

    pub fn lookup(&self, event: KeyEvent) -> Option<Action> {
        let combo = KeyCombo::from_event(event);
        self.combo_to_action.get(&combo).copied()
    }

    pub fn keys_for(&self, action: Action) -> String {
        self.action_to_labels
            .get(&action)
            .map(|keys| keys.join(" / "))
            .unwrap_or_default()
    }

    pub fn primary_key(&self, action: Action) -> String {
        self.action_to_labels
            .get(&action)
            .and_then(|keys| keys.first())
            .cloned()
            .unwrap_or_else(|| "-".to_string())
    }
}

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub config_path: PathBuf,
    pub global_dir: PathBuf,
    pub hurl_bin: String,
    pub check_updates: bool,
    pub editor: Option<String>,
    pub language: Language,
    pub density: UiDensity,
    pub theme: ThemeMode,
    pub sidebar_percent: u16,
    pub request_percent: u16,
    pub keymap: Keymap,
    pub env_memory: HashMap<String, String>,
}

pub fn default_config_dir() -> PathBuf {
    if let Some(home) = dirs::home_dir() {
        let xdg = home.join(".config").join("hurt");
        return xdg;
    }
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("hurt")
}

pub fn default_config_path() -> PathBuf {
    default_config_dir().join("config.toml")
}

pub fn expand_tilde(input: &str) -> PathBuf {
    if let Some(rest) = input.strip_prefix("~/") {
        if let Some(home) = dirs::home_dir() {
            return home.join(rest);
        }
    } else if input == "~" {
        if let Some(home) = dirs::home_dir() {
            return home;
        }
    }
    PathBuf::from(input)
}

impl AppConfig {
    pub fn load(
        override_config: Option<PathBuf>,
        override_global_dir: Option<PathBuf>,
        override_theme: Option<ThemeMode>,
    ) -> Result<Self> {
        let config_path = override_config.unwrap_or_else(default_config_path);
        if let Some(parent) = config_path.parent() {
            fs::create_dir_all(parent)
                .with_context(|| format!("创建配置目录失败: {}", parent.display()))?;
        }

        if !config_path.exists() {
            let default_raw = RawConfig::default();
            let content = render_initial_config(&default_raw)?;
            fs::write(&config_path, content)
                .with_context(|| format!("写入默认配置文件失败: {}", config_path.display()))?;
        }

        let raw_text = fs::read_to_string(&config_path)
            .with_context(|| format!("读取配置文件失败: {}", config_path.display()))?;
        let raw: RawConfig = toml::from_str(&raw_text)
            .with_context(|| format!("解析配置文件失败: {}", config_path.display()))?;

        let global_dir = override_global_dir.unwrap_or_else(|| expand_tilde(&raw.global_dir));
        ensure_global_dir_ready(&global_dir)?;
        let global_dir = global_dir.canonicalize().unwrap_or(global_dir);

        let keymap = Keymap::from_raw(&raw.keybindings);

        Ok(Self {
            config_path,
            global_dir,
            hurl_bin: raw.hurl_bin,
            check_updates: raw.check_updates,
            editor: raw.editor,
            language: raw.language,
            density: raw.density,
            theme: override_theme.unwrap_or(raw.theme),
            sidebar_percent: raw.sidebar_percent.clamp(16, 60),
            request_percent: raw.request_percent.clamp(20, 80),
            keymap,
            env_memory: raw.env_memory,
        })
    }

    pub fn resolve_editor(&self) -> String {
        if let Some(editor) = &self.editor {
            if !editor.trim().is_empty() {
                return editor.clone();
            }
        }
        std::env::var("VISUAL")
            .ok()
            .filter(|v| !v.trim().is_empty())
            .or_else(|| {
                std::env::var("EDITOR")
                    .ok()
                    .filter(|v| !v.trim().is_empty())
            })
            .unwrap_or_else(|| "vi".to_string())
    }

    pub fn save_theme(&mut self, mode: ThemeMode) -> Result<()> {
        self.theme = mode;
        self.upsert_top_level_key("theme", &format!("{:?}", mode.config_value()))
    }

    pub fn save_language(&mut self, language: Language) -> Result<()> {
        self.language = language;
        self.upsert_top_level_key("language", &format!("{:?}", language.config_value()))
    }

    pub fn save_density(&mut self, density: UiDensity) -> Result<()> {
        self.density = density;
        self.upsert_top_level_key("density", &format!("{:?}", density.config_value()))
    }

    pub fn save_layout(&mut self, sidebar_percent: u16, request_percent: u16) -> Result<()> {
        self.sidebar_percent = sidebar_percent.clamp(16, 60);
        self.request_percent = request_percent.clamp(20, 80);
        self.upsert_top_level_key("sidebar_percent", &self.sidebar_percent.to_string())?;
        self.upsert_top_level_key("request_percent", &self.request_percent.to_string())
    }

    pub fn save_global_dir(&mut self, raw_path: &str) -> Result<PathBuf> {
        let trimmed = raw_path.trim();
        if trimmed.is_empty() {
            return Err(anyhow::anyhow!(
                "全局目录路径不能为空 / Global dir cannot be empty"
            ));
        }
        let expanded = expand_tilde(trimmed);
        fs::create_dir_all(&expanded)
            .with_context(|| format!("创建全局目录失败: {}", expanded.display()))?;
        let canonical = expanded.canonicalize().unwrap_or(expanded);
        let stored = canonical.to_string_lossy().to_string();
        self.upsert_top_level_key("global_dir", &format!("{stored:?}"))?;
        self.global_dir = canonical.clone();
        Ok(canonical)
    }

    /// 读取某个工作目录记住的环境变量文件
    pub fn remembered_env(&self, local_root: &Path) -> Option<PathBuf> {
        self.env_memory
            .get(local_root.to_string_lossy().as_ref())
            .map(PathBuf::from)
    }

    /// 记住（或清除）某个工作目录下选中的环境变量文件，并写回配置文件
    pub fn save_env_memory(&mut self, local_root: &Path, env_path: Option<&Path>) -> Result<()> {
        let key = local_root.to_string_lossy().to_string();
        match env_path {
            Some(path) => {
                let value = path.to_string_lossy().to_string();
                self.env_memory.insert(key.clone(), value.clone());
                self.patch_table_key(
                    "env_memory",
                    &format!("{key:?}"),
                    Some(&format!("{value:?}")),
                )
            }
            None => {
                self.env_memory.remove(&key);
                self.patch_table_key("env_memory", &format!("{key:?}"), None)
            }
        }
    }

    /// 在不破坏注释的前提下增删某个表（如 [env_memory]）里的一条键值
    fn patch_table_key(&self, table: &str, key_toml: &str, value_toml: Option<&str>) -> Result<()> {
        let raw = fs::read_to_string(&self.config_path).unwrap_or_default();
        let header = format!("[{table}]");

        let mut before: Vec<String> = Vec::new();
        let mut entries: Vec<String> = Vec::new();
        let mut after: Vec<String> = Vec::new();
        let mut state = 0u8; // 0 = 表之前，1 = 表内，2 = 表之后
        let mut table_found = false;

        for line in raw.lines() {
            let trimmed = line.trim();
            let is_header = trimmed.starts_with('[') && !trimmed.starts_with("[[");
            if is_header {
                if trimmed == header {
                    state = 1;
                    table_found = true;
                    continue;
                } else if state == 1 {
                    state = 2;
                }
            }
            match state {
                0 => before.push(line.to_string()),
                1 => {
                    if let Some((lhs, _)) = trimmed.split_once('=') {
                        if lhs.trim() == key_toml {
                            continue;
                        }
                    }
                    entries.push(line.to_string());
                }
                _ => after.push(line.to_string()),
            }
        }

        if let Some(value) = value_toml {
            entries.push(format!("{key_toml} = {value}"));
        }

        let mut new_lines = before;
        if table_found || !entries.is_empty() {
            if !new_lines.is_empty()
                && !new_lines
                    .last()
                    .map(|l| l.trim().is_empty())
                    .unwrap_or(false)
            {
                new_lines.push(String::new());
            }
            new_lines.push(header);
            new_lines.extend(entries);
        }
        new_lines.extend(after);

        let mut final_text = new_lines.join("\n");
        final_text.push('\n');
        fs::write(&self.config_path, final_text).with_context(|| {
            format!("写入配置表 `{table}` 失败: {}", self.config_path.display())
        })?;
        Ok(())
    }

    fn upsert_top_level_key(&self, key: &str, value_toml: &str) -> Result<()> {
        let raw = fs::read_to_string(&self.config_path).unwrap_or_default();
        let replacement = format!("{key} = {value_toml}");
        let mut replaced = false;
        let mut in_table = false;
        let mut new_lines = Vec::new();

        let lines: Vec<&str> = raw.lines().collect();
        let mut insert_idx = None;

        for (idx, line) in lines.iter().enumerate() {
            let trimmed = line.trim_start();
            if trimmed.starts_with('[') && !trimmed.starts_with("[[") {
                if !replaced {
                    // 尽量插在表头上方空行/注释之前，保持顶部配置紧凑
                    let mut pos = idx;
                    while pos > 0 {
                        let prev = lines[pos - 1].trim();
                        if prev.is_empty() || prev.starts_with('#') {
                            pos -= 1;
                        } else {
                            break;
                        }
                    }
                    insert_idx = Some(pos);
                }
                in_table = true;
            }
            if !in_table && !replaced {
                if let Some((lhs, _)) = trimmed.split_once('=') {
                    if lhs.trim() == key {
                        new_lines.push(replacement.clone());
                        replaced = true;
                        continue;
                    }
                }
            }
            new_lines.push(line.to_string());
        }

        if !replaced {
            if let Some(pos) = insert_idx {
                new_lines.insert(pos, replacement);
            } else {
                new_lines.push(replacement);
            }
        }

        let mut final_text = new_lines.join("\n");
        final_text.push('\n');
        fs::write(&self.config_path, final_text)
            .with_context(|| format!("写入配置项 `{key}` 失败: {}", self.config_path.display()))?;
        Ok(())
    }
}

fn render_initial_config(raw: &RawConfig) -> Result<String> {
    let mut out = String::new();
    out.push_str(
        "# =============================================================================\n",
    );
    out.push_str("# hurt 全局配置文件 / Global Configuration\n");
    out.push_str("# TUI 中按 s 打开设置面板，按 K 直接编辑本文件并自动热重载。\n");
    out.push_str("# Press `s` for Settings UI, or `K` to edit this file with live reload.\n");
    out.push_str(
        "# =============================================================================\n\n",
    );

    out.push_str("# 界面语言 / Language: \"zh\" | \"en\"\n");
    out.push_str(&format!("language = {:?}\n\n", raw.language.config_value()));

    out.push_str("# 主题色卡 / Theme Preset（auto = 默认深色，仅当终端通过 COLORFGBG 报告浅色背景时用浅色）:\n");
    out.push_str("#   \"auto\" | \"github-light\" | \"flexoki-light\" | \"catppuccin-latte\"\n");
    out.push_str("#   \"tokyo-night\" | \"flexoki-dark\" | \"catppuccin-mocha\"\n");
    out.push_str(&format!("theme = {:?}\n\n", raw.theme.config_value()));

    out.push_str("# 界面排版密度 / UI Density: \"compact\" | \"normal\" | \"comfortable\"\n");
    out.push_str(&format!("density = {:?}\n\n", raw.density.config_value()));

    out.push_str("# 全局共享 .hurl 存储目录（在任意目录启动 hurt 均可访问）\n");
    out.push_str(
        "# Global shared .hurl directory (always accessible from any working directory)\n",
    );
    out.push_str(&format!("global_dir = {:?}\n\n", raw.global_dir));

    out.push_str("# hurl 可执行文件路径 / Path to hurl binary\n");
    out.push_str(&format!("hurl_bin = {:?}\n\n", raw.hurl_bin));

    out.push_str("# 启动 TUI 时后台检测新版本（GitHub Releases），可用环境变量 HURT_NO_UPDATE_CHECK=1 临时关闭\n");
    out.push_str("# Check for new releases on startup (disable with HURT_NO_UPDATE_CHECK=1)\n");
    out.push_str(&format!("check_updates = {}\n\n", raw.check_updates));

    out.push_str("# 外部编辑器（留空默认读取 $VISUAL / $EDITOR）\n");
    out.push_str("# External editor (defaults to $VISUAL / $EDITOR when omitted)\n");
    out.push_str("# editor = \"nvim\"\n\n");

    out.push_str("# 默认布局比例（百分比）/ Default layout split ratios (percentage)\n");
    out.push_str(&format!(
        "sidebar_percent = {}  # 左侧栏宽度 / Sidebar width (16-60)\n",
        raw.sidebar_percent
    ));
    out.push_str(&format!(
        "request_percent = {}  # 右上请求区高度 / Request pane height (20-80)\n\n",
        raw.request_percent
    ));

    out.push_str("# 自定义快捷键 / Custom Keybindings\n");
    out.push_str(
        "# 支持单键 (\"n\", \"N\")、组合键 (\"ctrl+r\", \"alt+e\", \"shift+tab\") 与多键列表\n",
    );
    out.push_str(
        "# Supports single keys, modifiers (ctrl/alt/shift), and multiple bindings per action\n",
    );
    out.push_str("[keybindings]\n");
    for action in Action::all() {
        if let Some(keys) = raw.keybindings.get(action.key_name()) {
            let serialized = keys
                .iter()
                .map(|k| format!("{k:?}"))
                .collect::<Vec<_>>()
                .join(", ");
            out.push_str(&format!(
                "{} = [{}]  # {} | {}\n",
                action.key_name(),
                serialized,
                action.label_in(Language::Zh),
                action.label_in(Language::En)
            ));
        }
    }

    out.push_str(
        "\n# 记忆的环境变量文件（按工作目录记住上次选择；在 TUI 里按 v 选择后自动写入）\n",
    );
    out.push_str(
        "# Remembered env file per working directory (auto-written when you pick one with `v`)\n",
    );
    out.push_str("[env_memory]\n");
    Ok(out)
}

fn ensure_global_dir_ready(global_dir: &Path) -> Result<()> {
    let newly_created = !global_dir.exists();
    fs::create_dir_all(global_dir)
        .with_context(|| format!("创建全局存储目录失败: {}", global_dir.display()))?;

    if newly_created {
        let demo_dir = global_dir.join("示例分组");
        fs::create_dir_all(&demo_dir)?;
        let demo_file = demo_dir.join("httpbin-get.hurl");
        if !demo_file.exists() {
            fs::write(
                &demo_file,
                "# 全局示例接口：任何目录下启动 hurt 均可查看并直接按 Enter 执行\n\
GET https://httpbin.org/get?from=hurt\n\
User-Agent: hurt-tui\n\
\n\
HTTP 200\n\
[Captures]\n\
origin_ip: jsonpath \"$.origin\"\n\
[Asserts]\n\
jsonpath \"$.args.from\" == \"hurt\"\n",
            )?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_key_combos_and_custom_override() {
        let ctrl_r = KeyCombo::parse("ctrl+r").expect("parse ctrl+r");
        assert_eq!(ctrl_r.code, KeyCode::Char('r'));
        assert_eq!(ctrl_r.modifiers, KeyModifiers::CONTROL);

        let shift_tab = KeyCombo::parse("shift+tab").expect("parse shift+tab");
        assert_eq!(shift_tab.code, KeyCode::BackTab);

        let mut custom = HashMap::new();
        custom.insert("run".to_string(), vec!["alt+x".to_string()]);
        let keymap = Keymap::from_raw(&custom);
        let event = KeyEvent::new(KeyCode::Char('x'), KeyModifiers::ALT);
        assert_eq!(keymap.lookup(event), Some(Action::Run));
    }

    #[test]
    fn check_update_has_default_keybinding() {
        let keymap = Keymap::from_raw(&HashMap::new());
        let event = KeyEvent::new(KeyCode::Char('U'), KeyModifiers::SHIFT);
        assert_eq!(keymap.lookup(event), Some(Action::CheckUpdate));
    }

    #[test]
    fn remembers_env_file_per_working_directory() {
        use std::time::{SystemTime, UNIX_EPOCH};
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("hurt-cfg-test-{nanos}"));
        fs::create_dir_all(&base).unwrap();
        let cfg_path = base.join("config.toml");
        let global = base.join("global");

        let mut cfg = AppConfig::load(Some(cfg_path.clone()), Some(global.clone()), None).unwrap();
        let root_a = base.join("a");
        let root_b = base.join("b");
        cfg.save_env_memory(&root_a, Some(Path::new("/tmp/a.env")))
            .unwrap();
        cfg.save_env_memory(&root_b, Some(Path::new("/tmp/b.env")))
            .unwrap();
        cfg.save_env_memory(&root_a, None).unwrap();

        let reloaded = AppConfig::load(Some(cfg_path.clone()), Some(global), None).unwrap();
        assert_eq!(reloaded.remembered_env(&root_a), None);
        assert_eq!(
            reloaded.remembered_env(&root_b),
            Some(PathBuf::from("/tmp/b.env"))
        );
        // 原有注释不应被破坏
        let text = fs::read_to_string(&cfg_path).unwrap();
        assert!(text.contains("# 主题色卡"));

        let _ = fs::remove_dir_all(&base);
    }
}
