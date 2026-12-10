use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum Language {
    #[default]
    Zh,
    En,
}

impl Language {
    pub fn toggle(self) -> Self {
        match self {
            Language::Zh => Language::En,
            Language::En => Language::Zh,
        }
    }

    pub fn config_value(self) -> &'static str {
        match self {
            Language::Zh => "zh",
            Language::En => "en",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::Zh => "中文 (zh)",
            Language::En => "English (en)",
        }
    }

    pub fn is_en(self) -> bool {
        self == Language::En
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
#[derive(Default)]
pub enum UiDensity {
    Compact,
    #[default]
    Normal,
    Comfortable,
}

impl UiDensity {
    pub fn next(self) -> Self {
        match self {
            UiDensity::Compact => UiDensity::Normal,
            UiDensity::Normal => UiDensity::Comfortable,
            UiDensity::Comfortable => UiDensity::Compact,
        }
    }

    pub fn prev(self) -> Self {
        match self {
            UiDensity::Compact => UiDensity::Comfortable,
            UiDensity::Normal => UiDensity::Compact,
            UiDensity::Comfortable => UiDensity::Normal,
        }
    }

    pub fn config_value(self) -> &'static str {
        match self {
            UiDensity::Compact => "compact",
            UiDensity::Normal => "normal",
            UiDensity::Comfortable => "comfortable",
        }
    }

    pub fn label(self, lang: Language) -> &'static str {
        match (self, lang) {
            (UiDensity::Compact, Language::Zh) => "紧凑 (Compact)",
            (UiDensity::Normal, Language::Zh) => "标准 (Normal)",
            (UiDensity::Comfortable, Language::Zh) => "宽松 (Comfortable)",
            (UiDensity::Compact, Language::En) => "Compact",
            (UiDensity::Normal, Language::En) => "Normal",
            (UiDensity::Comfortable, Language::En) => "Comfortable",
        }
    }

    pub fn show_dividers(self) -> bool {
        !matches!(self, UiDensity::Compact)
    }

    pub fn extra_padding(self) -> bool {
        matches!(self, UiDensity::Comfortable)
    }
}

pub fn t<'a>(lang: Language, zh: &'a str, en: &'a str) -> &'a str {
    match lang {
        Language::Zh => zh,
        Language::En => en,
    }
}
