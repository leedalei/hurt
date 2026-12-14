use ratatui::style::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
#[derive(Default)]
pub enum ThemeMode {
    #[default]
    Auto,
    Light,
    Dark,
    GithubLight,
    FlexokiLight,
    CatppuccinLatte,
    TokyoNight,
    FlexokiDark,
    CatppuccinMocha,
}

impl ThemeMode {
    pub fn config_value(self) -> &'static str {
        match self {
            ThemeMode::Auto => "auto",
            ThemeMode::Light => "light",
            ThemeMode::Dark => "dark",
            ThemeMode::GithubLight => "github-light",
            ThemeMode::FlexokiLight => "flexoki-light",
            ThemeMode::CatppuccinLatte => "catppuccin-latte",
            ThemeMode::TokyoNight => "tokyo-night",
            ThemeMode::FlexokiDark => "flexoki-dark",
            ThemeMode::CatppuccinMocha => "catppuccin-mocha",
        }
    }

    pub fn parse_str(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "auto" => Some(ThemeMode::Auto),
            "light" => Some(ThemeMode::Light),
            "dark" => Some(ThemeMode::Dark),
            "github-light" | "github" => Some(ThemeMode::GithubLight),
            "flexoki-light" => Some(ThemeMode::FlexokiLight),
            "catppuccin-latte" | "latte" => Some(ThemeMode::CatppuccinLatte),
            "tokyo-night" | "tokyonight" | "tokyo" => Some(ThemeMode::TokyoNight),
            "flexoki-dark" => Some(ThemeMode::FlexokiDark),
            "catppuccin-mocha" | "mocha" => Some(ThemeMode::CatppuccinMocha),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Auto => "自动",
            ThemeMode::Light => "浅色默认",
            ThemeMode::Dark => "深色默认",
            ThemeMode::GithubLight => "GitHub Light",
            ThemeMode::FlexokiLight => "Flexoki Light",
            ThemeMode::CatppuccinLatte => "Catppuccin Latte",
            ThemeMode::TokyoNight => "Tokyo Night",
            ThemeMode::FlexokiDark => "Flexoki Dark",
            ThemeMode::CatppuccinMocha => "Catppuccin Mocha",
        }
    }

    pub fn resolve(self) -> ThemePreset {
        match self {
            ThemeMode::Auto => detect_terminal_preset(),
            ThemeMode::Light | ThemeMode::GithubLight => ThemePreset::GithubLight,
            ThemeMode::FlexokiLight => ThemePreset::FlexokiLight,
            ThemeMode::CatppuccinLatte => ThemePreset::CatppuccinLatte,
            ThemeMode::Dark | ThemeMode::TokyoNight => ThemePreset::TokyoNight,
            ThemeMode::FlexokiDark => ThemePreset::FlexokiDark,
            ThemeMode::CatppuccinMocha => ThemePreset::CatppuccinMocha,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemePreset {
    GithubLight,
    FlexokiLight,
    CatppuccinLatte,
    TokyoNight,
    FlexokiDark,
    CatppuccinMocha,
}

impl ThemePreset {
    pub fn all() -> &'static [ThemePreset] {
        &[
            ThemePreset::GithubLight,
            ThemePreset::FlexokiLight,
            ThemePreset::CatppuccinLatte,
            ThemePreset::TokyoNight,
            ThemePreset::FlexokiDark,
            ThemePreset::CatppuccinMocha,
        ]
    }

    pub fn to_mode(self) -> ThemeMode {
        match self {
            ThemePreset::GithubLight => ThemeMode::GithubLight,
            ThemePreset::FlexokiLight => ThemeMode::FlexokiLight,
            ThemePreset::CatppuccinLatte => ThemeMode::CatppuccinLatte,
            ThemePreset::TokyoNight => ThemeMode::TokyoNight,
            ThemePreset::FlexokiDark => ThemeMode::FlexokiDark,
            ThemePreset::CatppuccinMocha => ThemeMode::CatppuccinMocha,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ThemePreset::GithubLight => "GitHub Light",
            ThemePreset::FlexokiLight => "Flexoki Light",
            ThemePreset::CatppuccinLatte => "Catppuccin Latte",
            ThemePreset::TokyoNight => "Tokyo Night",
            ThemePreset::FlexokiDark => "Flexoki Dark",
            ThemePreset::CatppuccinMocha => "Catppuccin Mocha",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            ThemePreset::GithubLight => "Light · 极简纯白冷灰，Linear / GitHub 风格",
            ThemePreset::FlexokiLight => "Light · 温暖纸张与低饱和墨水色卡",
            ThemePreset::CatppuccinLatte => "Light · 柔和柔雾浅灰白，久看不刺眼",
            ThemePreset::TokyoNight => "Dark  · 深邃静谧暗蓝，终端社区经典",
            ThemePreset::FlexokiDark => "Dark  · 沉静墨黑纸感，温润低对比",
            ThemePreset::CatppuccinMocha => "Dark  · 柔和深炭色卡，层次细腻",
        }
    }

    pub fn palette(self) -> Theme {
        match self {
            ThemePreset::GithubLight => Theme::github_light(),
            ThemePreset::FlexokiLight => Theme::flexoki_light(),
            ThemePreset::CatppuccinLatte => Theme::catppuccin_latte(),
            ThemePreset::TokyoNight => Theme::tokyo_night(),
            ThemePreset::FlexokiDark => Theme::flexoki_dark(),
            ThemePreset::CatppuccinMocha => Theme::catppuccin_mocha(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub canvas_bg: Color,
    pub modal_bg: Color,
    pub select_bg_focused: Color,
    pub select_bg_unfocused: Color,

    pub fg: Color,
    pub fg_muted: Color,
    pub fg_subtle: Color,
    pub separator: Color,

    pub border_focused: Color,
    pub border_unfocused: Color,
    pub border_editing: Color,
    pub border_danger: Color,

    pub accent: Color,
    pub accent_fg: Color,

    pub success: Color,
    pub warning: Color,
    pub danger: Color,

    // 仅用于编辑区 / 源码与 JSON 语法高亮（Flexoki 墨水色）
    pub syntax_comment: Color,
    pub syntax_section: Color,
    pub syntax_header_key: Color,
    pub syntax_url: Color,
    pub syntax_http_status: Color,
    pub syntax_method_get: Color,
    pub syntax_method_post: Color,
    pub syntax_method_put: Color,
    pub syntax_method_delete: Color,
    pub syntax_method_patch: Color,
    pub json_key: Color,
    pub json_string: Color,
    pub json_number: Color,
    pub json_bool: Color,
    pub json_null: Color,
}

impl Theme {
    /// GitHub / Linear Light — 极简纯白冷灰
    pub fn github_light() -> Self {
        Self {
            canvas_bg: Color::Rgb(255, 255, 255),
            modal_bg: Color::Rgb(246, 248, 250),
            select_bg_focused: Color::Rgb(235, 240, 247),
            select_bg_unfocused: Color::Rgb(244, 246, 249),

            fg: Color::Rgb(31, 35, 40),
            fg_muted: Color::Rgb(101, 109, 118),
            fg_subtle: Color::Rgb(158, 167, 176),
            separator: Color::Rgb(229, 233, 238),

            border_focused: Color::Rgb(87, 96, 106),
            border_unfocused: Color::Rgb(216, 222, 228),
            border_editing: Color::Rgb(26, 127, 55),
            border_danger: Color::Rgb(207, 34, 46),

            accent: Color::Rgb(9, 105, 218),
            accent_fg: Color::Rgb(255, 255, 255),

            success: Color::Rgb(26, 127, 55),
            warning: Color::Rgb(154, 103, 0),
            danger: Color::Rgb(207, 34, 46),

            syntax_comment: Color::Rgb(140, 149, 159),
            syntax_section: Color::Rgb(130, 80, 223),
            syntax_header_key: Color::Rgb(149, 56, 0),
            syntax_url: Color::Rgb(9, 105, 218),
            syntax_http_status: Color::Rgb(26, 127, 55),
            syntax_method_get: Color::Rgb(26, 127, 55),
            syntax_method_post: Color::Rgb(154, 103, 0),
            syntax_method_put: Color::Rgb(9, 105, 218),
            syntax_method_delete: Color::Rgb(207, 34, 46),
            syntax_method_patch: Color::Rgb(130, 80, 223),
            json_key: Color::Rgb(9, 105, 218),
            json_string: Color::Rgb(10, 48, 105),
            json_number: Color::Rgb(149, 56, 0),
            json_bool: Color::Rgb(26, 127, 55),
            json_null: Color::Rgb(130, 80, 223),
        }
    }

    /// Flexoki Light — 温暖纸墨色卡
    pub fn flexoki_light() -> Self {
        Self {
            canvas_bg: Color::Rgb(255, 252, 240),
            modal_bg: Color::Rgb(242, 240, 229),
            select_bg_focused: Color::Rgb(239, 237, 229),
            select_bg_unfocused: Color::Rgb(245, 244, 239),

            fg: Color::Rgb(28, 27, 26),
            fg_muted: Color::Rgb(111, 110, 105),
            fg_subtle: Color::Rgb(165, 163, 155),
            separator: Color::Rgb(226, 224, 215),

            border_focused: Color::Rgb(87, 86, 83),
            border_unfocused: Color::Rgb(220, 218, 208),
            border_editing: Color::Rgb(36, 131, 123),
            border_danger: Color::Rgb(175, 48, 41),

            accent: Color::Rgb(32, 94, 166),
            accent_fg: Color::Rgb(255, 252, 240),

            success: Color::Rgb(36, 131, 123),
            warning: Color::Rgb(173, 131, 1),
            danger: Color::Rgb(175, 48, 41),

            syntax_comment: Color::Rgb(159, 157, 150),
            syntax_section: Color::Rgb(94, 64, 157),
            syntax_header_key: Color::Rgb(188, 82, 21),
            syntax_url: Color::Rgb(32, 94, 166),
            syntax_http_status: Color::Rgb(36, 131, 123),
            syntax_method_get: Color::Rgb(36, 131, 123),
            syntax_method_post: Color::Rgb(188, 82, 21),
            syntax_method_put: Color::Rgb(32, 94, 166),
            syntax_method_delete: Color::Rgb(175, 48, 41),
            syntax_method_patch: Color::Rgb(94, 64, 157),
            json_key: Color::Rgb(32, 94, 166),
            json_string: Color::Rgb(102, 128, 11),
            json_number: Color::Rgb(188, 82, 21),
            json_bool: Color::Rgb(173, 131, 1),
            json_null: Color::Rgb(94, 64, 157),
        }
    }

    /// Catppuccin Latte — 柔和浅灰白
    pub fn catppuccin_latte() -> Self {
        Self {
            canvas_bg: Color::Rgb(239, 241, 245),
            modal_bg: Color::Rgb(230, 233, 239),
            select_bg_focused: Color::Rgb(220, 224, 232),
            select_bg_unfocused: Color::Rgb(230, 233, 239),

            fg: Color::Rgb(76, 79, 105),
            fg_muted: Color::Rgb(108, 111, 133),
            fg_subtle: Color::Rgb(156, 160, 176),
            separator: Color::Rgb(204, 208, 218),

            border_focused: Color::Rgb(108, 111, 133),
            border_unfocused: Color::Rgb(204, 208, 218),
            border_editing: Color::Rgb(64, 160, 43),
            border_danger: Color::Rgb(210, 15, 57),

            accent: Color::Rgb(30, 102, 245),
            accent_fg: Color::Rgb(239, 241, 245),

            success: Color::Rgb(64, 160, 43),
            warning: Color::Rgb(223, 142, 29),
            danger: Color::Rgb(210, 15, 57),

            syntax_comment: Color::Rgb(156, 160, 176),
            syntax_section: Color::Rgb(136, 57, 239),
            syntax_header_key: Color::Rgb(254, 100, 11),
            syntax_url: Color::Rgb(30, 102, 245),
            syntax_http_status: Color::Rgb(64, 160, 43),
            syntax_method_get: Color::Rgb(64, 160, 43),
            syntax_method_post: Color::Rgb(254, 100, 11),
            syntax_method_put: Color::Rgb(30, 102, 245),
            syntax_method_delete: Color::Rgb(210, 15, 57),
            syntax_method_patch: Color::Rgb(136, 57, 239),
            json_key: Color::Rgb(30, 102, 245),
            json_string: Color::Rgb(64, 160, 43),
            json_number: Color::Rgb(254, 100, 11),
            json_bool: Color::Rgb(223, 142, 29),
            json_null: Color::Rgb(136, 57, 239),
        }
    }

    /// Tokyo Night — 静谧暗蓝经典暗色
    pub fn tokyo_night() -> Self {
        Self {
            canvas_bg: Color::Rgb(26, 27, 38),
            modal_bg: Color::Rgb(36, 40, 59),
            select_bg_focused: Color::Rgb(41, 46, 66),
            select_bg_unfocused: Color::Rgb(31, 35, 53),

            fg: Color::Rgb(192, 202, 245),
            fg_muted: Color::Rgb(130, 139, 184),
            fg_subtle: Color::Rgb(86, 95, 137),
            separator: Color::Rgb(41, 46, 66),

            border_focused: Color::Rgb(122, 162, 247),
            border_unfocused: Color::Rgb(59, 66, 97),
            border_editing: Color::Rgb(115, 218, 202),
            border_danger: Color::Rgb(247, 118, 142),

            accent: Color::Rgb(122, 162, 247),
            accent_fg: Color::Rgb(26, 27, 38),

            success: Color::Rgb(115, 218, 202),
            warning: Color::Rgb(224, 175, 104),
            danger: Color::Rgb(247, 118, 142),

            syntax_comment: Color::Rgb(86, 95, 137),
            syntax_section: Color::Rgb(187, 154, 247),
            syntax_header_key: Color::Rgb(255, 158, 100),
            syntax_url: Color::Rgb(125, 207, 255),
            syntax_http_status: Color::Rgb(158, 206, 106),
            syntax_method_get: Color::Rgb(158, 206, 106),
            syntax_method_post: Color::Rgb(255, 158, 100),
            syntax_method_put: Color::Rgb(122, 162, 247),
            syntax_method_delete: Color::Rgb(247, 118, 142),
            syntax_method_patch: Color::Rgb(187, 154, 247),
            json_key: Color::Rgb(125, 207, 255),
            json_string: Color::Rgb(158, 206, 106),
            json_number: Color::Rgb(255, 158, 100),
            json_bool: Color::Rgb(224, 175, 104),
            json_null: Color::Rgb(187, 154, 247),
        }
    }

    /// Flexoki Dark — 低饱和度柔和墨黑
    pub fn flexoki_dark() -> Self {
        Self {
            canvas_bg: Color::Rgb(16, 15, 15),
            modal_bg: Color::Rgb(28, 27, 26),
            select_bg_focused: Color::Rgb(45, 44, 42),
            select_bg_unfocused: Color::Rgb(34, 33, 31),

            fg: Color::Rgb(206, 205, 195),
            fg_muted: Color::Rgb(135, 133, 128),
            fg_subtle: Color::Rgb(95, 93, 88),
            separator: Color::Rgb(52, 51, 49),

            border_focused: Color::Rgb(154, 151, 144),
            border_unfocused: Color::Rgb(52, 51, 49),
            border_editing: Color::Rgb(58, 169, 159),
            border_danger: Color::Rgb(209, 77, 65),

            accent: Color::Rgb(67, 133, 190),
            accent_fg: Color::Rgb(16, 15, 15),

            success: Color::Rgb(58, 169, 159),
            warning: Color::Rgb(208, 162, 21),
            danger: Color::Rgb(209, 77, 65),

            syntax_comment: Color::Rgb(111, 110, 105),
            syntax_section: Color::Rgb(139, 126, 200),
            syntax_header_key: Color::Rgb(218, 112, 44),
            syntax_url: Color::Rgb(67, 133, 190),
            syntax_http_status: Color::Rgb(58, 169, 159),
            syntax_method_get: Color::Rgb(58, 169, 159),
            syntax_method_post: Color::Rgb(218, 112, 44),
            syntax_method_put: Color::Rgb(67, 133, 190),
            syntax_method_delete: Color::Rgb(209, 77, 65),
            syntax_method_patch: Color::Rgb(139, 126, 200),
            json_key: Color::Rgb(67, 133, 190),
            json_string: Color::Rgb(135, 154, 57),
            json_number: Color::Rgb(218, 112, 44),
            json_bool: Color::Rgb(208, 162, 21),
            json_null: Color::Rgb(139, 126, 200),
        }
    }

    /// Catppuccin Mocha — 柔和深炭暗色
    pub fn catppuccin_mocha() -> Self {
        Self {
            canvas_bg: Color::Rgb(30, 30, 46),
            modal_bg: Color::Rgb(49, 50, 68),
            select_bg_focused: Color::Rgb(69, 71, 90),
            select_bg_unfocused: Color::Rgb(49, 50, 68),

            fg: Color::Rgb(205, 214, 244),
            fg_muted: Color::Rgb(166, 173, 200),
            fg_subtle: Color::Rgb(108, 112, 134),
            separator: Color::Rgb(69, 71, 90),

            border_focused: Color::Rgb(180, 190, 254),
            border_unfocused: Color::Rgb(69, 71, 90),
            border_editing: Color::Rgb(166, 227, 161),
            border_danger: Color::Rgb(243, 139, 168),

            accent: Color::Rgb(137, 180, 250),
            accent_fg: Color::Rgb(30, 30, 46),

            success: Color::Rgb(166, 227, 161),
            warning: Color::Rgb(249, 226, 175),
            danger: Color::Rgb(243, 139, 168),

            syntax_comment: Color::Rgb(108, 112, 134),
            syntax_section: Color::Rgb(203, 166, 247),
            syntax_header_key: Color::Rgb(250, 179, 135),
            syntax_url: Color::Rgb(137, 220, 235),
            syntax_http_status: Color::Rgb(166, 227, 161),
            syntax_method_get: Color::Rgb(166, 227, 161),
            syntax_method_post: Color::Rgb(250, 179, 135),
            syntax_method_put: Color::Rgb(137, 180, 250),
            syntax_method_delete: Color::Rgb(243, 139, 168),
            syntax_method_patch: Color::Rgb(203, 166, 247),
            json_key: Color::Rgb(137, 220, 235),
            json_string: Color::Rgb(166, 227, 161),
            json_number: Color::Rgb(250, 179, 135),
            json_bool: Color::Rgb(249, 226, 175),
            json_null: Color::Rgb(203, 166, 247),
        }
    }

    pub fn method_color(&self, method: &str) -> Color {
        match method.to_ascii_uppercase().as_str() {
            "GET" => self.syntax_method_get,
            "POST" => self.syntax_method_post,
            "PUT" => self.syntax_method_put,
            "DELETE" => self.syntax_method_delete,
            "PATCH" => self.syntax_method_patch,
            _ => self.fg_muted,
        }
    }
}

/// 根据终端上报的背景色（COLORFGBG，形如 "fg;bg"）选择主题。
/// 只有终端明确报告浅色背景（bg 为 7 或 15）时才用浅色，其余一律深色。
///
/// 不再参考系统外观（macOS AppleInterfaceStyle）：深色终端 + 浅色系统外观时，
/// 浅色主题会把整屏铺成白底，看起来就是一块白屏。
pub fn preset_from_colorfgbg(val: Option<&str>) -> ThemePreset {
    if let Some(val) = val {
        if let Some(bg_str) = val.split(';').next_back() {
            if let Ok(bg) = bg_str.trim().parse::<u8>() {
                if bg == 7 || bg == 15 {
                    return ThemePreset::GithubLight;
                }
            }
        }
    }
    ThemePreset::TokyoNight
}

pub fn detect_terminal_preset() -> ThemePreset {
    preset_from_colorfgbg(std::env::var("COLORFGBG").ok().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn light_only_when_terminal_reports_light_background() {
        assert_eq!(
            preset_from_colorfgbg(Some("0;15")),
            ThemePreset::GithubLight
        );
        assert_eq!(preset_from_colorfgbg(Some("0;7")), ThemePreset::GithubLight);
        assert_eq!(preset_from_colorfgbg(Some("15;0")), ThemePreset::TokyoNight);
        assert_eq!(preset_from_colorfgbg(Some("15;8")), ThemePreset::TokyoNight);
        assert_eq!(
            preset_from_colorfgbg(Some("garbage")),
            ThemePreset::TokyoNight
        );
        assert_eq!(preset_from_colorfgbg(None), ThemePreset::TokyoNight);
    }
}
