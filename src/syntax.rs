//! Dc-Notepad — syntax highlighting (syntect) and function-list extraction.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::i18n::Lang;
use crate::theme::{ThemeSpec, FONT_MONO_BOLD};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontFamily, FontId, Stroke};
use syntect::easy::HighlightLines;
use syntect::highlighting::{FontStyle, ThemeSet};
use syntect::parsing::{SyntaxReference, SyntaxSet};
use syntect::util::LinesWithEndings;

pub const PLAIN_TEXT: &str = "Plain Text";
pub const NOTEPADPP_THEME: &str = "Notepad++ Default";

pub fn is_markdown(syntax_name: &str) -> bool {
    syntax_name.to_lowercase().contains("markdown")
}

#[derive(Clone, Debug)]
pub struct MatchMark {
    pub start: usize,
    pub end: usize,
    pub bg: Option<Color32>,
    pub fg: Option<Color32>,
    pub bold: bool,
}

#[derive(Clone, Debug)]
pub struct FunctionEntry {
    pub line: usize,
    pub name: String,
}

pub struct SyntaxManager {
    pub syntax_set: SyntaxSet,
    pub theme_set: ThemeSet,
    pub language_names: Vec<String>,
}

impl SyntaxManager {
    pub fn new() -> Self {
        let syntax_set = SyntaxSet::load_defaults_newlines();
        let mut theme_set = ThemeSet::load_defaults();
        let mut cursor = std::io::Cursor::new(include_str!("../assets/themes/notepadpp-light.tmTheme"));
        if let Ok(theme) = ThemeSet::load_from_reader(&mut cursor) {
            theme_set.themes.insert(NOTEPADPP_THEME.to_string(), theme);
        }
        let mut language_names: Vec<String> = syntax_set
            .syntaxes()
            .iter()
            .filter(|s| !s.hidden && !s.name.starts_with("Plain Text"))
            .map(|s| s.name.clone())
            .collect();
        language_names.sort_by_key(|a| a.to_lowercase());
        language_names.dedup();
        language_names.insert(0, PLAIN_TEXT.to_string());
        Self {
            syntax_set,
            theme_set,
            language_names,
        }
    }

    pub fn display_name<'a>(&self, name: &'a str, lang: Lang) -> &'a str {
        if name == PLAIN_TEXT {
            lang.pick("纯文本", "Plain Text")
        } else {
            name
        }
    }

    pub fn normalize_name(&self, name: &str) -> String {
        if self.syntax_set.find_syntax_by_name(name).is_some() {
            name.to_string()
        } else {
            PLAIN_TEXT.to_string()
        }
    }

    pub fn detect_by_path(&self, path: &std::path::Path) -> String {
        let file_name = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default();
        if let Some(syn) = self.syntax_set.find_syntax_by_extension(file_name) {
            return syn.name.clone();
        }
        if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
            if let Some(syn) = self.syntax_set.find_syntax_by_extension(ext) {
                return syn.name.clone();
            }
        }
        PLAIN_TEXT.to_string()
    }

    pub fn detect_by_first_line(&self, line: &str) -> Option<String> {
        self.syntax_set
            .find_syntax_by_first_line(line)
            .map(|s| s.name.clone())
    }

    fn syntax(&self, name: &str) -> Option<&SyntaxReference> {
        self.syntax_set.find_syntax_by_name(name)
    }

    pub fn sytect_theme_name(&self, theme: &ThemeSpec) -> &'static str {
        if self.theme_set.themes.contains_key(theme.syntect) {
            theme.syntect
        } else {
            theme.syntect // &'static str already; kept explicit for clarity
        }
    }

    /// Build an egui layout job with syntect colors and search-match backgrounds.
    /// `plain_only` is used as a fast path for very large documents.
    pub fn layout_job(
        &self,
        text: &str,
        syntax_name: &str,
        theme: &ThemeSpec,
        font_size: f32,
        marks: &[MatchMark],
        wrap_width: f32,
        plain_only: bool,
    ) -> LayoutJob {
        let font_id = FontId::new(font_size, FontFamily::Monospace);
        let bold_font_id = FontId::new(font_size, FontFamily::Name(FONT_MONO_BOLD.into()));
        let base_color = theme.plain_editor_text();
        let base_format = TextFormat {
            font_id: font_id.clone(),
            color: base_color,
            line_height: Some(crate::theme::line_height(font_size)),
            ..Default::default()
        };

        if !plain_only && is_markdown(syntax_name) {
            return crate::markdown::layout_job(text, theme, font_size, marks);
        }

        let mut job = LayoutJob::default();
        job.wrap.max_width = wrap_width;
        job.wrap.break_anywhere = false;

        if marks.is_empty() && (plain_only || syntax_name == PLAIN_TEXT || self.syntax(syntax_name).is_none())
        {
            if !text.is_empty() {
                job.append(text, 0.0, base_format);
            }
            return job;
        }

        let syntax = if plain_only || syntax_name == PLAIN_TEXT {
            None
        } else {
            self.syntax(syntax_name)
        };
        let Some(syntax) = syntax else {
            let mut cursor = 0usize;
            if !text.is_empty() {
                push_marked(&mut job, text, 0, &base_format, marks, &mut cursor);
            }
            return job;
        };

        let syntect_theme = self.theme_set.themes.get(theme.syntect);
        let Some(syntect_theme) = syntect_theme else {
            let mut cursor = 0usize;
            push_marked(&mut job, text, 0, &base_format, marks, &mut cursor);
            return job;
        };

        let mut highlighter = HighlightLines::new(syntax, syntect_theme);
        let mut mark_cursor = 0usize;
        let mut offset = 0usize;
        for line in LinesWithEndings::from(text) {
            let regions = match highlighter.highlight_line(line, &self.syntax_set) {
                Ok(regions) => regions,
                Err(_) => {
                    let fmt = base_format.clone();
                    push_marked(&mut job, line, offset, &fmt, marks, &mut mark_cursor);
                    offset += line.len();
                    continue;
                }
            };
            for (style, piece) in regions {
                if piece.is_empty() {
                    continue;
                }
                let fg = Color32::from_rgb(
                    style.foreground.r,
                    style.foreground.g,
                    style.foreground.b,
                );
                let fmt = TextFormat {
                    font_id: if style.font_style.contains(FontStyle::BOLD) {
                        bold_font_id.clone()
                    } else {
                        font_id.clone()
                    },
                    color: fg,
                    underline: if style.font_style.contains(FontStyle::UNDERLINE) {
                        Stroke::new(1.0_f32, fg)
                    } else {
                        Stroke::NONE
                    },
                    line_height: Some(crate::theme::line_height(font_size)),
                    ..Default::default()
                };
                push_marked(&mut job, piece, offset, &fmt, marks, &mut mark_cursor);
                offset += piece.len();
            }
        }
        job
    }
}
pub(crate) fn push_marked(
    job: &mut LayoutJob,
    piece: &str,
    piece_start: usize,
    fmt: &TextFormat,
    marks: &[MatchMark],
    cursor: &mut usize,
) {
    let piece_end = piece_start + piece.len();
    while *cursor < marks.len() && marks[*cursor].end <= piece_start {
        *cursor += 1;
    }
    let mut pos = piece_start;
    let mut idx = *cursor;
    while idx < marks.len() && marks[idx].start < piece_end && pos < piece_end {
        let m = &marks[idx];
        if m.start >= piece_end {
            break;
        }
        if m.start > pos {
            job.append(&piece[pos - piece_start..m.start - piece_start], 0.0, fmt.clone());
            pos = m.start;
        }
        let seg_end = m.end.min(piece_end);
        if seg_end > pos {
            let mut mfmt = fmt.clone();
            if let Some(bg) = m.bg {
                mfmt.background = bg;
            }
            if let Some(fg) = m.fg {
                mfmt.color = fg;
            }
            if m.bold {
                mfmt.font_id = FontId::new(mfmt.font_id.size, FontFamily::Name(FONT_MONO_BOLD.into()));
            }
            job.append(
                &piece[pos - piece_start..seg_end - piece_start],
                0.0,
                mfmt,
            );
            pos = seg_end;
        }
        if m.end <= piece_end {
            idx += 1;
        } else {
            break;
        }
    }
    if pos < piece_end {
        job.append(&piece[pos - piece_start..], 0.0, fmt.clone());
    }
    while *cursor < marks.len() && marks[*cursor].end <= piece_end {
        *cursor += 1;
    }
}

/// A lightweight function/class outline used by the "Function List" sidebar.
pub fn extract_functions(syntax_name: &str, text: &str) -> Vec<FunctionEntry> {    let mut out = Vec::new();
    let name_l = syntax_name.to_lowercase();
    let patterns: Vec<&str> = if name_l.contains("rust") {
        vec![
            r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:async\s+)?(?:unsafe\s+)?(?:const\s+)?fn\s+([A-Za-z_]\w*)",
            r"^\s*(?:pub(?:\([^)]*\))?\s+)?(?:struct|enum|trait)\s+([A-Za-z_]\w*)",
            r"^\s*impl(?:<[^>]*>)?\s+(?:[\w:]+\s+for\s+)?([A-Za-z_]\w*)",
        ]
    } else if name_l.contains("python") {
        vec![
            r"^\s*(?:async\s+)?def\s+([A-Za-z_]\w*)",
            r"^\s*class\s+([A-Za-z_]\w*)",
        ]
    } else if name_l.contains("javascript") || name_l.contains("typescript") || name_l.contains("jsx") {
        vec![
            r"^\s*(?:export\s+)?(?:default\s+)?(?:async\s+)?function\s*\*?\s*([A-Za-z_$][\w$]*)",
            r"^\s*(?:export\s+)?(?:const|let|var)\s+([A-Za-z_$][\w$]*)\s*=\s*(?:async\s*)?(?:function|\()",
            r"^\s*class\s+([A-Za-z_$][\w$]*)",
            r"^\s*(?:public|private|protected|static|async|get|set|\s)*([A-Za-z_$][\w$]*)\s*\([^;]*\)\s*\{",
        ]
    } else if name_l.contains("go") && !name_l.contains("django") {
        vec![r"^\s*func\s+(?:\([^)]*\)\s*)?([A-Za-z_]\w*)\s*\("]
    } else if name_l.contains("java") || name_l.contains("c#") || name_l.contains("c++") || name_l.contains("c") || name_l.contains("php") || name_l.contains("kotlin") || name_l.contains("swift") || name_l.contains("objective") {
        vec![
            r"^\s*(?:(?:public|private|protected|internal|static|final|abstract|virtual|override|inline|extern|async|synchronized|native|unsafe|\s)*)[\w:<>,\*&\~\[\]]+\s+([A-Za-z_~]\w*)\s*\([^;]*\)\s*(?:const\s*)?(?:throws\s+[\w,\s]+)?\{?\s*$",
            r"^\s*(?:class|struct|interface|enum|trait|namespace)\s+([A-Za-z_]\w*)",
        ]
    } else if name_l.contains("ruby") {
        vec![r"^\s*def\s+(?:self\.)?([A-Za-z_]\w*[?!]?)", r"^\s*(?:class|module)\s+([A-Za-z_]\w*)"]
    } else if name_l.contains("shell") || name_l.contains("bash") {
        vec![r"^\s*(?:function\s+)?([A-Za-z_]\w*)\s*\(\s*\)\s*\{"]
    } else {
        Vec::new()
    };

    let compiled: Vec<regex::Regex> = patterns
        .into_iter()
        .filter_map(|p| regex::Regex::new(p).ok())
        .collect();
    if compiled.is_empty() {
        return out;
    }
    let skip = [
        "if", "for", "while", "switch", "catch", "return", "sizeof", "else", "do", "new",
        "function", "elseif", "elif", "with", "when", "match",
    ];
    for (i, line) in text.lines().enumerate() {
        if line.len() > 400 {
            continue;
        }
        for re in &compiled {
            if let Some(caps) = re.captures(line) {
                if let Some(m) = caps.get(1) {
                    let name = m.as_str().to_string();
                    if !name.is_empty() && !skip.contains(&name.as_str()) {
                        out.push(FunctionEntry { line: i, name });
                        break;
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::theme::THEMES;

    // The editor only reuses the highlight cache when `job.text` equals the
    // buffer text; a mismatch silently degrades every frame to plain black.
    #[test]
    fn layout_job_text_matches_source() {
        let mgr = SyntaxManager::new();
        let text = "pub fn main() {\n    let x = \"hi\"; // note\n}\nuse a::b;\n";
        let job = mgr.layout_job(text, "Rust", &THEMES[0], 13.0, &[], f32::INFINITY, false);
        assert_eq!(job.text, text);
        let colors: std::collections::BTreeSet<_> = job
            .sections
            .iter()
            .map(|s| (s.format.color.r(), s.format.color.g(), s.format.color.b()))
            .collect();
        assert!(colors.len() > 2, "expected syntax colors, got {colors:?}");
    }

    #[test]
    fn markdown_layout_job_text_matches_source() {
        let mgr = SyntaxManager::new();
        let text = "# Title\n\nSome **bold** text and `code`.\n";
        let job = mgr.layout_job(text, "Markdown", &THEMES[0], 13.0, &[], f32::INFINITY, false);
        assert_eq!(job.text, text);
    }
}
