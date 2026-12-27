//! Dc-Notepad — bilingual UI helper (简体中文 / English).
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Lang {
    #[default]
    Zh,
    En,
}

impl Lang {
    /// Pick the Chinese or English text for the current UI language.
    pub fn pick<'a>(self, zh: &'a str, en: &'a str) -> &'a str {
        match self {
            Lang::Zh => zh,
            Lang::En => en,
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            Lang::Zh => Lang::En,
            Lang::En => Lang::Zh,
        }
    }
}

/// Shortcut for `lang.pick(zh, en)`.
pub fn t<'a>(lang: Lang, zh: &'a str, en: &'a str) -> &'a str {
    lang.pick(zh, en)
}

pub const APP_NAME: &str = "Dc-Notepad";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const AUTHOR_CN: &str = "邓振华（网名：邓草）";
pub const AUTHOR_EN: &str = "Deng Zhenhua (Deng Cao)";
pub const WEBSITE: &str = "http://d.5300.cn";
pub const GITHUB_URL: &str = "https://github.com/dengcao/Dc-Notepad";
pub const GITEE_URL: &str = "https://gitee.com/dengzhenhua/Dc-Notepad";
pub const NPP_URL: &str = "https://github.com/notepad-plus-plus/notepad-plus-plus";
