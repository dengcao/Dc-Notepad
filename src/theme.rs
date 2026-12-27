//! Dc-Notepad — editor color schemes, fonts, and egui styling.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::i18n::Lang;
use eframe::egui::{
    self, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Margin, Stroke,
    TextStyle, ThemePreference, Visuals,
};
use std::sync::Arc;

const FONT_NOTO: &str = "dc_noto_sans_sc";
const FONT_MSYH: &str = "dc_msyh";
const FONT_MSYH_LIGHT: &str = "dc_msyh_light";
pub const FONT_FAMILY_MENU: &str = "dc_menu";
const FONT_CASCADIA: &str = "dc_cascadia_mono";
const FONT_CASCADIA_BOLD: &str = "dc_cascadia_mono_bold";
pub const FONT_MONO_BOLD: &str = "dc_cascadia_mono_bold";

/// Editor baseline-to-baseline spacing, relative to the font size. egui's
/// default row height is noticeably tighter than Notepad++.
pub const LINE_HEIGHT_SCALE: f32 = 1.5;

pub fn line_height(font_size: f32) -> f32 {
    font_size * LINE_HEIGHT_SCALE
}

pub fn install_fonts(ctx: &Context) {
    let mut fonts = FontDefinitions::default();
    let read_first = |paths: &[&str]| -> Option<Vec<u8>> { paths.iter().find_map(|p| std::fs::read(p).ok()) };
    let sys_ui = read_first(&["C:/Windows/Fonts/msyh.ttc", "C:/Windows/Fonts/msyh.ttf"]);
    let sys_ui_light =
        read_first(&["C:/Windows/Fonts/msyhl.ttc", "C:/Windows/Fonts/msyhl.ttf"]).or_else(|| sys_ui.clone());
    let has_sys_ui = sys_ui.is_some();
    if let Some(bytes) = sys_ui {
        fonts.font_data.insert(
            FONT_MSYH.to_string(),
            Arc::new(FontData::from_owned(bytes)),
        );
    }
    if let Some(bytes) = sys_ui_light {
        fonts.font_data.insert(
            FONT_MSYH_LIGHT.to_string(),
            Arc::new(FontData::from_owned(bytes)),
        );
    }
    fonts.font_data.insert(
        FONT_NOTO.to_string(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/NotoSansSC-VF.ttf"
        ))),
    );
    fonts.font_data.insert(
        FONT_CASCADIA.to_string(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/CascadiaMono.ttf"
        ))),
    );
    fonts.font_data.insert(
        FONT_CASCADIA_BOLD.to_string(),
        Arc::new(FontData::from_static(include_bytes!(
            "../assets/fonts/CascadiaMono-Bold.ttf"
        ))),
    );
    fonts
        .families
        .entry(FontFamily::Proportional)
        .or_default()
        .insert(0, FONT_NOTO.to_string());
    // Prefer the system UI font (Microsoft YaHei on Windows) for crisp text.
    if has_sys_ui {
        fonts
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, FONT_MSYH.to_string());
    }
    // Menu bar uses the light face of the system UI font: crisp but not bold at 14px.
    let mut menu_family = Vec::new();
    if fonts.font_data.contains_key(FONT_MSYH_LIGHT) {
        menu_family.push(FONT_MSYH_LIGHT.to_string());
    }
    if has_sys_ui {
        menu_family.push(FONT_MSYH.to_string());
    }
    menu_family.push(FONT_NOTO.to_string());
    fonts
        .families
        .insert(FontFamily::Name(FONT_FAMILY_MENU.into()), menu_family);
    let mono = fonts.families.entry(FontFamily::Monospace).or_default();
    mono.insert(0, FONT_CASCADIA.to_string());
    mono.insert(1, FONT_NOTO.to_string());
    let mono_bold = fonts
        .families
        .entry(FontFamily::Name(FONT_MONO_BOLD.into()))
        .or_default();
    mono_bold.insert(0, FONT_CASCADIA_BOLD.to_string());
    mono_bold.insert(1, FONT_NOTO.to_string());
    ctx.set_fonts(fonts);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSpec {
    pub id: &'static str,
    pub dark: bool,
    pub syntect: &'static str,
    pub editor_bg: u32,
    pub editor_fg: u32,
    pub gutter_bg: u32,
    pub gutter_fg: u32,
    pub gutter_active: u32,
    pub line_highlight: u32,
    pub selection: u32,
    pub caret: u32,
    pub bookmark: u32,
    pub match_bg: u32,
    pub match_active_bg: u32,
    pub match_active_fg: u32,
    pub panel_bg: u32,
    pub toolbar_bg: u32,
    pub toolbar_border: u32,
    pub tab_bar_bg: u32,
    pub tab_bg: u32,
    pub tab_active_bg: u32,
    pub tab_indicator: u32,
    pub brace_highlight: u32,
    pub status_bg: u32,
    pub border: u32,
    pub text: u32,
    pub muted: u32,
    pub accent: u32,
    pub widget_bg: u32,
    pub hover_bg: u32,
    pub hover_border: u32,
    pub menu_bg: u32,
}

impl ThemeSpec {
    pub fn name(&self, lang: Lang) -> &'static str {
        match (self.id, lang) {
            ("classic", Lang::Zh) => "经典浅色 (Classic)",
            ("classic", Lang::En) => "Classic Light",
            ("obsidian", Lang::Zh) => "黑曜石暗色 (Obsidian)",
            ("obsidian", Lang::En) => "Obsidian Dark",
            ("eighties", Lang::Zh) => "八十年代暗色 (Eighties)",
            ("eighties", Lang::En) => "Eighties Dark",
            ("mocha", Lang::Zh) => "摩卡暗色 (Mocha)",
            ("mocha", Lang::En) => "Mocha Dark",
            ("solarized_light", Lang::Zh) => "Solarized 浅色",
            ("solarized_light", Lang::En) => "Solarized Light",
            ("solarized_dark", Lang::Zh) => "Solarized 暗色",
            ("solarized_dark", Lang::En) => "Solarized Dark",
            _ => "Classic Light",
        }
    }

    pub fn c(hex: u32) -> Color32 {
        Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
    }

    pub fn plain_editor_text(&self) -> Color32 {
        Self::c(self.editor_fg)
    }
}

pub const THEMES: [ThemeSpec; 6] = [
    ThemeSpec {
        id: "classic",
        dark: false,
        syntect: "Notepad++ Default",
        editor_bg: 0xFFFFFF,
        editor_fg: 0x000000,
        gutter_bg: 0xE4E4E4,
        gutter_fg: 0x808080,
        gutter_active: 0x808080,
        line_highlight: 0xE8E8FF,
        selection: 0xC0C0C0,
        caret: 0x8000FF,
        bookmark: 0x0000FF,
        match_bg: 0x0080FF,
        match_active_bg: 0xFF0000,
        match_active_fg: 0x000000,
        panel_bg: 0xF0F0F0,
        toolbar_bg: 0xFFFFFF,
        toolbar_border: 0xDCDCDC,
        tab_bar_bg: 0xF0F0F0,
        tab_bg: 0xE4E4E4,
        tab_active_bg: 0xF0F0F0,
        tab_indicator: 0xFAAA3C,
        brace_highlight: 0xFF0000,
        status_bg: 0xF0F0F0,
        border: 0xABADB3,
        text: 0x000000,
        muted: 0x808080,
        accent: 0x2F6FEB,
        widget_bg: 0xFDFDFD,
        hover_bg: 0xCCE8FF,
        hover_border: 0x91C9F7,
        menu_bg: 0xFFFFFF,
    },
    ThemeSpec {
        id: "obsidian",
        dark: true,
        syntect: "base16-ocean.dark",
        editor_bg: 0x1E1E1E,
        editor_fg: 0xD4D4D4,
        gutter_bg: 0x252526,
        gutter_fg: 0x858585,
        gutter_active: 0xFFFFFF,
        line_highlight: 0x2A2D2E,
        selection: 0x264F78,
        caret: 0xAEAFAD,
        bookmark: 0x4FC1FF,
        match_bg: 0x5A5320,
        match_active_bg: 0xD18616,
        match_active_fg: 0x1E1E1E,
        panel_bg: 0x252526,
        toolbar_bg: 0x2D2D30,
        toolbar_border: 0x3F3F46,
        tab_bar_bg: 0x2D2D2D,
        tab_bg: 0x2D2D2D,
        tab_active_bg: 0x1E1E1E,
        tab_indicator: 0x007ACC,
        brace_highlight: 0xFFB74D,
        status_bg: 0x2D2D30,
        border: 0x3F3F46,
        text: 0xE6E6E6,
        muted: 0x9A9A9A,
        accent: 0x007ACC,
        widget_bg: 0x333337,
        hover_bg: 0x3E3E42,
        hover_border: 0x007ACC,
        menu_bg: 0x2B2B2E,
    },
    ThemeSpec {
        id: "eighties",
        dark: true,
        syntect: "base16-eighties.dark",
        editor_bg: 0x2D2D2D,
        editor_fg: 0xD3D0C8,
        gutter_bg: 0x262626,
        gutter_fg: 0x7A7A7A,
        gutter_active: 0xFFFFFF,
        line_highlight: 0x353535,
        selection: 0x515151,
        caret: 0xF2F0E8,
        bookmark: 0x66D9EF,
        match_bg: 0x5F5326,
        match_active_bg: 0xF99157,
        match_active_fg: 0x242424,
        panel_bg: 0x262626,
        toolbar_bg: 0x303030,
        toolbar_border: 0x444444,
        tab_bar_bg: 0x2A2A2A,
        tab_bg: 0x2A2A2A,
        tab_active_bg: 0x2D2D2D,
        tab_indicator: 0xF2777A,
        brace_highlight: 0xF99157,
        status_bg: 0x303030,
        border: 0x444444,
        text: 0xE0DDD5,
        muted: 0x9C9990,
        accent: 0xF2777A,
        widget_bg: 0x3A3A3A,
        hover_bg: 0x484848,
        hover_border: 0xF2777A,
        menu_bg: 0x2E2E2E,
    },
    ThemeSpec {
        id: "mocha",
        dark: true,
        syntect: "base16-mocha.dark",
        editor_bg: 0x3B3228,
        editor_fg: 0xD0C8C0,
        gutter_bg: 0x332B22,
        gutter_fg: 0x8E8175,
        gutter_active: 0xF5EEEE,
        line_highlight: 0x453B2F,
        selection: 0x645240,
        caret: 0xF5EEEE,
        bookmark: 0x8AB3B5,
        match_bg: 0x665A2A,
        match_active_bg: 0xD28B71,
        match_active_fg: 0x2A231C,
        panel_bg: 0x332B22,
        toolbar_bg: 0x3B3228,
        toolbar_border: 0x54483B,
        tab_bar_bg: 0x352D25,
        tab_bg: 0x352D25,
        tab_active_bg: 0x3B3228,
        tab_indicator: 0xD28B71,
        brace_highlight: 0xD28B71,
        status_bg: 0x332B22,
        border: 0x54483B,
        text: 0xE9E0D7,
        muted: 0xA6988B,
        accent: 0xD28B71,
        widget_bg: 0x4A3F33,
        hover_bg: 0x594C3F,
        hover_border: 0xD28B71,
        menu_bg: 0x372F26,
    },
    ThemeSpec {
        id: "solarized_light",
        dark: false,
        syntect: "Solarized (light)",
        editor_bg: 0xFDF6E3,
        editor_fg: 0x586E75,
        gutter_bg: 0xEEE8D5,
        gutter_fg: 0x93A1A1,
        gutter_active: 0x073642,
        line_highlight: 0xF3ECDA,
        selection: 0xD9E3C5,
        caret: 0x073642,
        bookmark: 0x268BD2,
        match_bg: 0xF5DE8A,
        match_active_bg: 0xCB8B26,
        match_active_fg: 0x002B36,
        panel_bg: 0xEEE8D5,
        toolbar_bg: 0xE7E0CC,
        toolbar_border: 0xC9C1AB,
        tab_bar_bg: 0xE2DBC7,
        tab_bg: 0xE2DBC7,
        tab_active_bg: 0xFDF6E3,
        tab_indicator: 0x268BD2,
        brace_highlight: 0xCB8B26,
        status_bg: 0xE7E0CC,
        border: 0xC9C1AB,
        text: 0x3B4A4F,
        muted: 0x7A898E,
        accent: 0x268BD2,
        widget_bg: 0xF7F1DF,
        hover_bg: 0xE4DEC9,
        hover_border: 0x93A1A1,
        menu_bg: 0xFAF4E2,
    },
    ThemeSpec {
        id: "solarized_dark",
        dark: true,
        syntect: "Solarized (dark)",
        editor_bg: 0x002B36,
        editor_fg: 0x93A1A1,
        gutter_bg: 0x073642,
        gutter_fg: 0x586E75,
        gutter_active: 0xFDF6E3,
        line_highlight: 0x0A3A46,
        selection: 0x14505E,
        caret: 0xFDF6E3,
        bookmark: 0x268BD2,
        match_bg: 0x5A4A16,
        match_active_bg: 0xB58900,
        match_active_fg: 0x002B36,
        panel_bg: 0x073642,
        toolbar_bg: 0x06313C,
        toolbar_border: 0x17505E,
        tab_bar_bg: 0x05303A,
        tab_bg: 0x05303A,
        tab_active_bg: 0x002B36,
        tab_indicator: 0x268BD2,
        brace_highlight: 0xB58900,
        status_bg: 0x06313C,
        border: 0x17505E,
        text: 0xD6DFE0,
        muted: 0x7E959B,
        accent: 0x268BD2,
        widget_bg: 0x10414D,
        hover_bg: 0x165362,
        hover_border: 0x268BD2,
        menu_bg: 0x073642,
    },
];

pub fn theme_by_id(id: &str) -> ThemeSpec {
    THEMES
        .iter()
        .copied()
        .find(|t| t.id == id)
        .unwrap_or(THEMES[0])
}

pub fn apply_style(ctx: &Context, spec: &ThemeSpec) {
    ctx.set_theme(if spec.dark {
        ThemePreference::Dark
    } else {
        ThemePreference::Light
    });

    let mut style = (*ctx.style()).clone();
    let mut visuals = if spec.dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let c = ThemeSpec::c;
    let text = c(spec.text);
    let border = c(spec.border);
    let widget_bg = c(spec.widget_bg);
    let hover = c(spec.hover_bg);
    let accent = c(spec.accent);

    visuals.dark_mode = spec.dark;
    visuals.override_text_color = None;
    visuals.panel_fill = c(spec.panel_bg);
    visuals.window_fill = if spec.id == "classic" {
        c(spec.panel_bg)
    } else {
        c(spec.menu_bg)
    };
    visuals.extreme_bg_color = c(spec.editor_bg);
    visuals.faint_bg_color = c(spec.tab_bg);
    visuals.code_bg_color = c(spec.gutter_bg);
    visuals.hyperlink_color = accent;
    visuals.window_stroke = Stroke::new(1.0_f32, border);
    visuals.window_corner_radius = CornerRadius::same(4);
    visuals.menu_corner_radius = CornerRadius::same(2);
    visuals.selection.bg_fill = c(spec.selection);
    visuals.selection.stroke = if spec.id == "classic" {
        Stroke::NONE
    } else {
        Stroke::new(1.0_f32, c(spec.caret).gamma_multiply(0.55))
    };
    visuals.text_cursor.stroke = Stroke::new(if spec.id == "classic" { 1.0_f32 } else { 1.5_f32 }, c(spec.caret));

    let radius = CornerRadius::same(2);
    visuals.widgets.noninteractive = egui::style::WidgetVisuals {
        bg_fill: c(spec.panel_bg),
        weak_bg_fill: c(spec.panel_bg),
        bg_stroke: Stroke::new(1.0_f32, border),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0_f32, text),
        expansion: 0.0,
    };
    visuals.widgets.inactive = egui::style::WidgetVisuals {
        bg_fill: widget_bg,
        weak_bg_fill: widget_bg,
        bg_stroke: Stroke::new(1.0_f32, border.gamma_multiply(0.7)),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0_f32, text),
        expansion: 0.0,
    };
    let hover_border = c(spec.hover_border);
    visuals.widgets.hovered = egui::style::WidgetVisuals {
        bg_fill: hover,
        weak_bg_fill: hover,
        bg_stroke: Stroke::new(1.0_f32, hover_border),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0_f32, text),
        expansion: 0.0,
    };
    // egui 0.31 derives Visuals::strong_text_color() from widgets.active.fg_stroke,
    // so a white fg here would make every RichText::strong() label invisible on
    // light themes. The active accent fill is light enough for body text.
    visuals.widgets.active = egui::style::WidgetVisuals {
        bg_fill: accent,
        weak_bg_fill: accent,
        bg_stroke: Stroke::new(1.0_f32, accent),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0_f32, text),
        expansion: 0.0,
    };
    visuals.widgets.open = egui::style::WidgetVisuals {
        bg_fill: hover,
        weak_bg_fill: hover,
        bg_stroke: Stroke::new(1.0_f32, hover_border),
        corner_radius: radius,
        fg_stroke: Stroke::new(1.0_f32, text),
        expansion: 0.0,
    };
    style.visuals = visuals;

    style.text_styles.insert(TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
    style.text_styles.insert(TextStyle::Body, FontId::new(12.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Button, FontId::new(12.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Heading, FontId::new(15.0, FontFamily::Proportional));
    style
        .text_styles
        .insert(TextStyle::Monospace, FontId::new(13.0, FontFamily::Monospace));

    style.spacing.item_spacing = egui::vec2(5.0, 3.0);
    style.spacing.button_padding = egui::vec2(8.0, 3.5);
    style.spacing.menu_margin = Margin::same(5);
    style.spacing.window_margin = Margin::same(12);
    style.spacing.indent = 16.0;
    style.spacing.scroll.bar_width = 11.0;
    style.spacing.interact_size.y = 24.0;
    ctx.set_style(style);
}
