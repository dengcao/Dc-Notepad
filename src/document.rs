//! Dc-Notepad — document model, undo/redo, bookmarks, and line operations.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::encoding::{self, LineEnding, TextEncoding};
use crate::syntax::PLAIN_TEXT;
use eframe::egui::text::LayoutJob;
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

const UNDO_LIMIT: usize = 100;
const UNDO_LIMIT_LARGE: usize = 15;
const LARGE_DOC: usize = 2 * 1024 * 1024;
const BURST_PAUSE: f64 = 0.65;

#[derive(Clone, Debug)]
struct Snapshot {
    text: String,
    cursor: usize,
    anchor: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseMode {
    Upper,
    Lower,
    Proper,
    Sentence,
    Invert,
    Random,
}

#[derive(Clone, Debug)]
pub struct Document {
    pub id: u64,
    pub path: Option<PathBuf>,
    pub title: String,
    pub text: String,
    pub saved_text: String,
    pub encoding: TextEncoding,
    pub eol: LineEnding,
    pub syntax: String,
    pub modified: bool,
    pub cursor_char: usize,
    pub sel_anchor: usize,
    pub cursor_line: usize,
    pub cursor_col: usize,
    pub sel_chars: usize,
    pub bookmarks: BTreeSet<usize>,
    pub pending_selection: Option<(usize, usize)>,
    pub pending_scroll_line: Option<usize>,
    pub highlight_cache: Option<LayoutJob>,
    pub revision: u64,
    pub read_only: bool,
    pub disk_mtime: Option<u64>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
    pub(crate) last_committed_text: String,
    last_committed_cursor: usize,
    last_committed_anchor: usize,
    burst_active: bool,
    last_edit_time: f64,
}

impl Document {
    pub fn new_untitled(id: u64, number: usize) -> Self {
        let eol = LineEnding::default_for_os();
        Self {
            id,
            path: None,
            title: format!("new {}", number),
            text: String::new(),
            saved_text: String::new(),
            encoding: TextEncoding::Utf8,
            eol,
            syntax: PLAIN_TEXT.to_string(),
            modified: false,
            cursor_char: 0,
            sel_anchor: 0,
            cursor_line: 1,
            cursor_col: 1,
            sel_chars: 0,
            bookmarks: BTreeSet::new(),
            pending_selection: None,
            pending_scroll_line: None,
            highlight_cache: None,
            revision: 0,
            read_only: false,
            disk_mtime: None,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            last_committed_text: String::new(),
            last_committed_cursor: 0,
            last_committed_anchor: 0,
            burst_active: false,
            last_edit_time: 0.0,
        }
    }

    pub fn from_bytes(
        id: u64,
        path: Option<PathBuf>,
        bytes: &[u8],
        syntax_hint: Option<String>,
        make_syntax: &dyn Fn(&Path) -> String,
    ) -> Self {
        let (raw, enc) = TextEncoding::decode(bytes);
        let eol = encoding::detect_line_ending(&raw).unwrap_or_else(LineEnding::default_for_os);
        let text = encoding::normalize_newlines(&raw);
        let (title, syntax) = if let Some(p) = &path {
            let title = p
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("untitled")
                .to_string();
            let syntax = make_syntax(p);
            if syntax == PLAIN_TEXT {
                if let Some(first) = text.lines().next() {
                    if let Some(detected) = syntax_hint.as_ref().filter(|_| first.starts_with("#!")) {
                        let _ = detected;
                    }
                }
            }
            (title, syntax)
        } else {
            ("untitled".to_string(), PLAIN_TEXT.to_string())
        };
        let mut doc = Self::new_untitled(id, 1);
        doc.path = path;
        doc.title = title;
        doc.encoding = enc;
        doc.eol = eol;
        doc.syntax = syntax;
        doc.saved_text = text.clone();
        doc.last_committed_text = text.clone();
        doc.text = text;
        doc.invalidate_highlight();
        doc
    }

    pub fn from_path(
        id: u64,
        path: &Path,
        make_syntax: &dyn Fn(&Path) -> String,
        first_line_syntax: &dyn Fn(&str) -> Option<String>,
    ) -> Result<Self, String> {
        let bytes = fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
        let mut doc = Self::from_bytes(id, Some(path.to_path_buf()), &bytes, None, make_syntax);
        if let Some(first) = doc.text.lines().next() {
            if let Some(syn) = first_line_syntax(first) {
                if doc.syntax == PLAIN_TEXT {
                    doc.syntax = syn;
                }
            }
        }
        Ok(doc)
    }

    pub fn file_label(&self) -> String {
        match &self.path {
            Some(p) => p.display().to_string(),
            None => self.title.clone(),
        }
    }

    pub fn invalidate_highlight(&mut self) {
        self.highlight_cache = None;
        self.revision = self.revision.wrapping_add(1);
    }

    pub fn commit_now(&mut self) {
        self.commit_burst();
    }

    pub fn undo_clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.burst_active = false;
    }

    pub fn load_disk_text(&mut self, text: String, enc: TextEncoding, eol: LineEnding) {
        self.commit_burst();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.burst_active = false;
        self.text = text.clone();
        self.saved_text = text.clone();
        self.last_committed_text = text;
        self.encoding = enc;
        self.eol = eol;
        self.modified = false;
        self.cursor_char = 0;
        self.sel_anchor = 0;
        self.pending_selection = Some((0, 0));
        self.invalidate_highlight();
        self.update_cursor_metrics();
    }

    pub fn line_count(&self) -> usize {
        self.text.bytes().filter(|b| *b == b'\n').count() + 1
    }

    pub fn char_len(&self) -> usize {
        self.text.chars().count()
    }

    pub fn char_to_byte(&self, char_idx: usize) -> usize {
        self.text
            .char_indices()
            .nth(char_idx)
            .map(|(b, _)| b)
            .unwrap_or(self.text.len())
    }

    pub fn byte_to_char(&self, byte_idx: usize) -> usize {
        let mut b = byte_idx.min(self.text.len());
        while b > 0 && !self.text.is_char_boundary(b) {
            b -= 1;
        }
        self.text[..b].chars().count()
    }

    pub fn line_col_at(&self, char_idx: usize) -> (usize, usize) {
        let byte = self.char_to_byte(char_idx);
        let before = &self.text[..byte];
        let line = before.bytes().filter(|b| *b == b'\n').count() + 1;
        let line_start = before.rfind('\n').map(|p| p + 1).unwrap_or(0);
        let col = self.text[line_start..byte].chars().count() + 1;
        (line, col)
    }

    pub fn update_cursor_metrics(&mut self) {
        let maxc = self.char_len();
        self.cursor_char = self.cursor_char.min(maxc);
        self.sel_anchor = self.sel_anchor.min(maxc);
        let (line, col) = self.line_col_at(self.cursor_char);
        self.cursor_line = line;
        self.cursor_col = col;
        self.sel_chars = self.cursor_char.abs_diff(self.sel_anchor);
    }

    pub fn selected_char_range(&self) -> (usize, usize) {
        let a = self.cursor_char.min(self.sel_anchor);
        let b = self.cursor_char.max(self.sel_anchor);
        (a, b)
    }

    pub fn selected_text(&self) -> &str {
        let (a, b) = self.selected_char_range();
        if a == b {
            return "";
        }
        let (ba, bb) = (self.char_to_byte(a), self.char_to_byte(b));
        &self.text[ba..bb]
    }

    pub fn line_start_char(&self, line_idx0: usize) -> usize {
        if line_idx0 == 0 {
            return 0;
        }
        let mut seen = 0usize;
        let mut byte_start = 0usize;
        let mut found = false;
        for (i, b) in self.text.bytes().enumerate() {
            if b == b'\n' {
                seen += 1;
                if seen == line_idx0 {
                    byte_start = i + 1;
                    found = true;
                    break;
                }
            }
        }
        if !found {
            return self.char_len();
        }
        self.byte_to_char(byte_start)
    }

    /// Returns (start_byte, content_end_byte, end_with_newline_byte) for a 0-based line.
    pub fn line_byte_bounds(&self, line_idx0: usize) -> (usize, usize, usize) {
        let bytes = self.text.as_bytes();
        let mut start = 0usize;
        let mut line = 0usize;
        while line < line_idx0 {
            match bytes[start..].iter().position(|b| *b == b'\n') {
                Some(pos) => {
                    start += pos + 1;
                    line += 1;
                }
                None => return (bytes.len(), bytes.len(), bytes.len()),
            }
        }
        match bytes[start..].iter().position(|b| *b == b'\n') {
            Some(pos) => (start, start + pos, start + pos + 1),
            None => (start, bytes.len(), bytes.len()),
        }
    }

    pub fn line_text(&self, line_idx0: usize) -> &str {
        let (s, e, _) = self.line_byte_bounds(line_idx0);
        &self.text[s..e]
    }

    pub fn line_comment_tokens(syntax: &str) -> Option<(&'static str, &'static str)> {
        let s = syntax.to_lowercase();
        if s.contains("html") || s.contains("xml") || s.contains("markdown") {
            None
        } else if s.contains("python")
            || s.contains("shell")
            || s.contains("bash")
            || s.contains("ruby")
            || s.contains("perl")
            || s.contains("yaml")
            || s.contains("toml")
            || s.contains("makefile")
            || s.contains("r ")
            || s == "r"
            || s.contains("dockerfile")
        {
            Some(("# ", ""))
        } else if s.contains("sql") || s.contains("lua") || s.contains("haskell") {
            Some(("-- ", ""))
        } else if s.contains("batch") {
            Some(("REM ", ""))
        } else if s.contains("ini") || s.contains("properties") {
            Some(("; ", ""))
        } else if s.contains("css") || s.contains("scss") || s.contains("less") {
            Some(("/* ", " */"))
        } else {
            Some(("// ", ""))
        }
    }

    pub fn block_comment_tokens(syntax: &str) -> Option<(&'static str, &'static str)> {
        let s = syntax.to_lowercase();
        if s.contains("html") || s.contains("xml") || s.contains("markdown") {
            Some(("<!-- ", " -->"))
        } else if s == "lua" {
            Some(("--[[ ", " ]]"))
        } else if s == "c"
            || s.contains("c++")
            || s.contains("c#")
            || s.contains("css")
            || s.contains("java")
            || s.contains("javascript")
            || s.contains("typescript")
            || s.contains("rust")
            || s.contains("php")
            || s.contains("sql")
            || s.contains("swift")
            || s.contains("kotlin")
            || s.contains("scala")
            || s.contains("objective-c")
            || s.contains("go")
        {
            Some(("/* ", " */"))
        } else {
            None
        }
    }

    /// Find the bracket pair that encloses or starts/ends at `pos_char`.
    pub fn matching_bracket(&self, pos_char: usize) -> Option<(usize, usize)> {
        let chars: Vec<char> = self.text.chars().collect();
        let pair_of = |c: char| -> Option<char> {
            match c {
                '(' => Some(')'),
                ')' => Some('('),
                '[' => Some(']'),
                ']' => Some('['),
                '{' => Some('}'),
                '}' => Some('{'),
                _ => None,
            }
        };
        let try_at = |i: usize| -> Option<(usize, usize)> {
            let c = *chars.get(i)?;
            let mate = pair_of(c)?;
            let opening = matches!(c, '(' | '[' | '{');
            let mut depth = 1usize;
            if opening {
                for (j, &d) in chars.iter().enumerate().skip(i + 1) {
                    if d == c {
                        depth += 1;
                    } else if d == mate {
                        depth -= 1;
                        if depth == 0 {
                            return Some((i, j));
                        }
                    }
                }
            } else {
                for (j, &d) in chars.iter().enumerate().take(i).rev() {
                    if d == c {
                        depth += 1;
                    } else if d == mate {
                        depth -= 1;
                        if depth == 0 {
                            return Some((j, i));
                        }
                    }
                }
            }
            None
        };
        try_at(pos_char).or_else(|| if pos_char > 0 { try_at(pos_char - 1) } else { None })
    }

    // ----------------------------------------------------------------- edit history

    fn undo_limit(&self) -> usize {
        if self.text.len() > LARGE_DOC {
            UNDO_LIMIT_LARGE
        } else {
            UNDO_LIMIT
        }
    }

    fn push_undo(&mut self, snap: Snapshot) {
        self.undo_stack.push(snap);
        let limit = self.undo_limit();
        if self.undo_stack.len() > limit {
            let drop_n = self.undo_stack.len() - limit;
            self.undo_stack.drain(0..drop_n);
        }
    }

    fn commit_burst(&mut self) {
        if self.burst_active {
            self.last_committed_text = self.text.clone();
            self.last_committed_cursor = self.cursor_char;
            self.last_committed_anchor = self.sel_anchor;
            self.burst_active = false;
        }
    }

    /// Close a typing burst after a short pause so the next keystroke starts a new undo step.
    pub fn sync_burst(&mut self, now: f64) {
        if self.burst_active && now - self.last_edit_time > BURST_PAUSE {
            self.commit_burst();
        }
    }

    /// Called after the TextEdit widget reports a user edit.
    pub fn note_user_edit(&mut self, now: f64) {
        if self.burst_active && now - self.last_edit_time > BURST_PAUSE {
            self.commit_burst();
        }
        if !self.burst_active {
            self.push_undo(Snapshot {
                text: self.last_committed_text.clone(),
                cursor: self.last_committed_cursor,
                anchor: self.last_committed_anchor,
            });
            self.redo_stack.clear();
            self.burst_active = true;
        }
        self.last_edit_time = now;
        self.modified = true;
        self.invalidate_highlight();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty() || self.burst_active
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    pub fn undo(&mut self) -> bool {
        self.commit_burst();
        let Some(snap) = self.undo_stack.pop() else {
            return false;
        };
        self.redo_stack.push(Snapshot {
            text: self.text.clone(),
            cursor: self.cursor_char,
            anchor: self.sel_anchor,
        });
        self.text = snap.text;
        self.cursor_char = snap.cursor.min(self.char_len());
        self.sel_anchor = snap.anchor.min(self.char_len());
        self.last_committed_text = self.text.clone();
        self.last_committed_cursor = self.cursor_char;
        self.last_committed_anchor = self.sel_anchor;
        self.modified = self.text != self.saved_text;
        self.invalidate_highlight();
        self.pending_selection = Some((self.cursor_char, self.sel_anchor));
        self.update_cursor_metrics();
        true
    }

    pub fn redo(&mut self) -> bool {
        self.commit_burst();
        let Some(snap) = self.redo_stack.pop() else {
            return false;
        };
        self.undo_stack.push(Snapshot {
            text: self.text.clone(),
            cursor: self.cursor_char,
            anchor: self.sel_anchor,
        });
        self.text = snap.text;
        self.cursor_char = snap.cursor.min(self.char_len());
        self.sel_anchor = snap.anchor.min(self.char_len());
        self.last_committed_text = self.text.clone();
        self.last_committed_cursor = self.cursor_char;
        self.last_committed_anchor = self.sel_anchor;
        self.modified = self.text != self.saved_text;
        self.invalidate_highlight();
        self.pending_selection = Some((self.cursor_char, self.sel_anchor));
        self.update_cursor_metrics();
        true
    }

    /// Programmatic whole-buffer edit that participates in undo/redo.
    pub fn replace_text(&mut self, new_text: String, new_primary: usize, new_secondary: Option<usize>) -> bool {
        if new_text == self.text {
            if let Some(sec) = new_secondary {
                self.pending_selection = Some((new_primary, sec));
                self.cursor_char = new_primary;
                self.sel_anchor = sec;
                self.update_cursor_metrics();
            }
            return false;
        }
        self.commit_burst();
        self.push_undo(Snapshot {
            text: self.text.clone(),
            cursor: self.cursor_char,
            anchor: self.sel_anchor,
        });
        self.redo_stack.clear();
        self.text = new_text;
        let maxc = self.char_len();
        self.cursor_char = new_primary.min(maxc);
        self.sel_anchor = new_secondary.unwrap_or(new_primary).min(maxc);
        self.last_committed_text = self.text.clone();
        self.last_committed_cursor = self.cursor_char;
        self.last_committed_anchor = self.sel_anchor;
        self.modified = self.text != self.saved_text;
        self.invalidate_highlight();
        self.pending_selection = Some((self.cursor_char, self.sel_anchor));
        self.update_cursor_metrics();
        true
    }

    /// Replace the current selection (or insert at caret) with `text`.
    pub fn insert_text(&mut self, text: &str) -> bool {
        let (a, b) = self.selected_char_range();
        let (ba, bb) = (self.char_to_byte(a), self.char_to_byte(b));
        let mut new_text = String::with_capacity(self.text.len() + text.len());
        new_text.push_str(&self.text[..ba]);
        new_text.push_str(text);
        new_text.push_str(&self.text[bb..]);
        let caret = a + text.chars().count();
        self.replace_text(new_text, caret, None)
    }

    pub fn mark_saved(&mut self, path: Option<PathBuf>, title: Option<String>, encoding: TextEncoding, eol: LineEnding) {
        self.commit_burst();
        if let Some(p) = path {
            self.path = Some(p);
        }
        if let Some(t) = title {
            self.title = t;
        }
        self.encoding = encoding;
        self.eol = eol;
        self.saved_text = self.text.clone();
        self.last_committed_text = self.text.clone();
        self.modified = false;
    }

    // ----------------------------------------------------------------- line operations

    /// (first_line, last_line) 0-based covering the selection or the caret line.
    pub fn selected_line_range(&self) -> (usize, usize) {
        let (a, b) = self.selected_char_range();
        let (la, la_col) = self.line_col_at(a);
        let (lb, _) = self.line_col_at(b);
        let mut first = la - 1;
        let mut last = lb - 1;
        if b > a && la_col == 1 && last > first {
            last -= 1;
        }
        first = first.min(self.line_count().saturating_sub(1));
        last = last.min(self.line_count().saturating_sub(1));
        if last < first {
            last = first;
        }
        (first, last)
    }

    pub fn duplicate_line(&mut self) -> bool {
        let line = self.cursor_line.saturating_sub(1);
        let (s, ce, ew) = self.line_byte_bounds(line);
        let mut new_text = String::with_capacity(self.text.len() + (ce - s) + 1);
        let caret_col = self.cursor_char - self.byte_to_char(s);
        if ew > ce {
            new_text.push_str(&self.text[..ew]);
            new_text.push_str(&self.text[s..ew]);
            new_text.push_str(&self.text[ew..]);
            let new_line_start = self.byte_to_char(ew);
            let caret = new_line_start + caret_col.min(self.text[s..ce].chars().count());
            self.replace_text(new_text, caret, None)
        } else {
            new_text.push_str(&self.text[..ew]);
            new_text.push('\n');
            new_text.push_str(&self.text[s..ew]);
            let new_line_start = self.text[..ew].chars().count() + 1;
            let caret = new_line_start + caret_col.min(self.text[s..ce].chars().count());
            self.replace_text(new_text, caret, None)
        }
    }

    pub fn delete_line(&mut self) -> bool {
        let line = self.cursor_line.saturating_sub(1);
        let (s, ce, ew) = self.line_byte_bounds(line);
        let (mut rs, mut re) = (s, ew);
        if ew == ce && s > 0 {
            rs = s - 1;
        } else if ew == ce && s == 0 {
            re = ce;
        }
        let mut new_text = String::with_capacity(self.text.len());
        new_text.push_str(&self.text[..rs]);
        new_text.push_str(&self.text[re..]);
        let caret = self.byte_to_char(rs.min(new_text.len()));
        let caret = caret.min(new_text.chars().count());
        self.replace_text(new_text, caret, None)
    }

    pub fn move_line(&mut self, up: bool) -> bool {
        let line = self.cursor_line.saturating_sub(1);
        let total = self.line_count();
        let col = self.cursor_char - self.byte_to_char(self.line_byte_bounds(line).0);
        if up && line == 0 {
            return false;
        }
        if !up && line + 1 >= total {
            return false;
        }
        let (a, b) = if up { (line - 1, line) } else { (line, line + 1) };
        let (sa, _, ewa) = self.line_byte_bounds(a);
        let (sb, ceb, ewb) = self.line_byte_bounds(b);
        let block_a_text = &self.text[sa..ewa];
        let block_b_content = &self.text[sb..ceb];
        let block_b_full = &self.text[sb..ewb];
        let a_has_nl = ewa > self.line_byte_bounds(a).1;
        let b_has_nl = ewb > ceb;
        let mut middle = String::new();
        if b_has_nl {
            middle.push_str(block_b_full);
            middle.push_str(block_a_text);
        } else {
            if a_has_nl {
                middle.push_str(block_b_content);
                middle.push('\n');
                middle.push_str(block_a_text.trim_end_matches('\n'));
            } else {
                middle.push_str(block_b_full);
                middle.push('\n');
                middle.push_str(block_a_text);
            }
        }
        let mut new_text = String::with_capacity(self.text.len());
        new_text.push_str(&self.text[..sa]);
        new_text.push_str(&middle);
        new_text.push_str(&self.text[ewb..]);
        // Locate the moved line in the new text.
        let moved_line = if up { a } else { b };
        let (ms, _, _) = Self::bounds_in(&new_text, moved_line);
        let new_col = col.min(new_text[ms..].split('\n').next().unwrap_or("").chars().count());
        let caret = new_text[..ms].chars().count() + new_col;
        self.replace_text(new_text, caret, None)
    }

    fn bounds_in(text: &str, line_idx0: usize) -> (usize, usize, usize) {
        let bytes = text.as_bytes();
        let mut start = 0usize;
        let mut line = 0usize;
        while line < line_idx0 {
            match bytes[start..].iter().position(|b| *b == b'\n') {
                Some(pos) => {
                    start += pos + 1;
                    line += 1;
                }
                None => return (bytes.len(), bytes.len(), bytes.len()),
            }
        }
        match bytes[start..].iter().position(|b| *b == b'\n') {
            Some(pos) => (start, start + pos, start + pos + 1),
            None => (start, bytes.len(), bytes.len()),
        }
    }

    pub fn toggle_comment(&mut self) -> bool {
        let Some((prefix, suffix)) = Self::line_comment_tokens(&self.syntax) else {
            return false;
        };
        let (first, last) = self.selected_line_range();
        let mut lines: Vec<String> = self.text.split('\n').map(|s| s.to_string()).collect();
        if lines.is_empty() {
            return false;
        }
        let mut all_commented = true;
        let mut any_nonempty = false;
        for line in &lines[first..=last.min(lines.len() - 1)] {
            let trimmed = line.trim_start();
            if trimmed.is_empty() {
                continue;
            }
            any_nonempty = true;
            let ok = trimmed.starts_with(prefix.trim_end())
                && (suffix.is_empty() || trimmed.trim_end().ends_with(suffix.trim_start()) || trimmed.ends_with(suffix.trim_start()));
            if !ok {
                all_commented = false;
                break;
            }
        }
        if !any_nonempty {
            all_commented = false;
        }
        let last = last.min(lines.len().saturating_sub(1));
        for line in &mut lines[first..=last] {
            if all_commented {
                if let Some(pos) = line.find(prefix.trim_end()) {
                    let mut new_line = String::new();
                    new_line.push_str(&line[..pos]);
                    new_line.push_str(&line[pos + prefix.trim_end().len()..]);
                    let mut new_line = new_line.trim_end().to_string();
                    if !suffix.is_empty() && new_line.ends_with(suffix.trim_start()) {
                        let cut = new_line.len() - suffix.trim_start().len();
                        new_line.truncate(cut);
                        while new_line.ends_with(' ') && !line[..pos].ends_with(' ') {
                            new_line.pop();
                        }
                    }
                    *line = new_line;
                }
            } else if !line.trim().is_empty() {
                let indent_len = line.len() - line.trim_start().len();
                let mut new_line = String::new();
                new_line.push_str(&line[..indent_len]);
                new_line.push_str(prefix);
                new_line.push_str(line.trim_start());
                if !suffix.is_empty() {
                    new_line.push_str(suffix);
                }
                *line = new_line;
            }
        }
        let new_text = lines.join("\n");
        let caret = self.line_start_char(first);
        self.replace_text(new_text, caret, None)
    }

    pub fn trim_trailing_whitespace(&mut self) -> bool {
        let new_text: String = self
            .text
            .split('\n')
            .map(|l| l.trim_end_matches([' ', '\t']))
            .collect::<Vec<_>>()
            .join("\n");
        let caret = self.cursor_char.min(new_text.chars().count());
        self.replace_text(new_text, caret, None)
    }

    fn split_content_lines(&self) -> (Vec<String>, bool) {
        let trailing = self.text.ends_with('\n');
        let mut lines: Vec<String> = self.text.split('\n').map(|s| s.to_string()).collect();
        if trailing {
            lines.pop();
        }
        (lines, trailing)
    }

    fn join_content_lines(&self, lines: &[String], trailing: bool) -> String {
        let mut out = lines.join("\n");
        if trailing {
            out.push('\n');
        }
        out
    }

    fn replace_with_caret(&mut self, new_text: String, caret: usize) -> bool {
        if new_text == self.text {
            return false;
        }
        let caret = caret.min(new_text.chars().count());
        self.replace_text(new_text, caret, None)
    }

    fn line_caret(&self, new_text: &str, line0: usize, col0: usize) -> usize {
        let total = new_text.split('\n').count().max(1);
        let line = line0.min(total - 1);
        let (ms, me, _) = Self::bounds_in(new_text, line);
        let col = col0.min(new_text[ms..me].chars().count());
        new_text[..ms].chars().count() + col
    }

    pub fn sort_lines(&mut self) -> bool {
        self.sort_lines_order(false)
    }

    pub fn sort_lines_order(&mut self, descending: bool) -> bool {
        let (mut lines, trailing) = self.split_content_lines();
        if lines.is_empty() {
            return false;
        }
        let (a, b) = self.selected_char_range();
        let has_sel = b > a;
        let (first, last) = self.selected_line_range();
        if has_sel && last > first && last < lines.len() {
            lines[first..=last].sort_by(|x, y| if descending { y.cmp(x) } else { x.cmp(y) });
        } else {
            lines.sort_by(|x, y| if descending { y.cmp(x) } else { x.cmp(y) });
        }
        let new_text = self.join_content_lines(&lines, trailing);
        let caret_line = self.cursor_line.saturating_sub(1).min(lines.len().saturating_sub(1));
        let (ms, _, _) = Self::bounds_in(&new_text, caret_line);
        let caret = new_text[..ms].chars().count();
        self.replace_with_caret(new_text, caret)
    }

    pub fn remove_duplicate_lines(&mut self, consecutive_only: bool) -> bool {
        let (mut lines, trailing) = self.split_content_lines();
        if lines.is_empty() {
            return false;
        }
        let (a, b) = self.selected_char_range();
        let has_sel = b > a;
        let (first, last) = self.selected_line_range();
        let last = last.min(lines.len().saturating_sub(1));
        let (start, end) = if has_sel && last > first {
            (first, last + 1)
        } else {
            (0, lines.len())
        };
        let mut kept: Vec<String> = Vec::with_capacity(end - start);
        if consecutive_only {
            for line in &lines[start..end] {
                if kept.last().map(|l| l == line).unwrap_or(false) {
                    continue;
                }
                kept.push(line.clone());
            }
        } else {
            let mut seen = std::collections::HashSet::new();
            for line in &lines[start..end] {
                if seen.insert(line.clone()) {
                    kept.push(line.clone());
                }
            }
        }
        lines.splice(start..end, kept);
        let new_text = self.join_content_lines(&lines, trailing);
        let caret = self.line_caret(&new_text, self.cursor_line.saturating_sub(1), self.cursor_col.saturating_sub(1));
        self.replace_with_caret(new_text, caret)
    }

    pub fn remove_empty_lines(&mut self, blank_chars: bool) -> bool {
        let (lines, trailing) = self.split_content_lines();
        if lines.is_empty() {
            return false;
        }
        let (a, b) = self.selected_char_range();
        let has_sel = b > a;
        let (first, last) = self.selected_line_range();
        let last = last.min(lines.len().saturating_sub(1));
        let is_empty = |l: &String| if blank_chars { l.trim().is_empty() } else { l.is_empty() };
        let mut out: Vec<String> = Vec::with_capacity(lines.len());
        let mut removed_any = false;
        for (i, line) in lines.iter().enumerate() {
            let in_span = !has_sel || (i >= first && i <= last);
            if in_span && is_empty(line) {
                removed_any = true;
                continue;
            }
            out.push(line.clone());
        }
        if !removed_any {
            return false;
        }
        let new_text = self.join_content_lines(&out, trailing);
        let caret_line = self.cursor_line.saturating_sub(1).min(out.len().saturating_sub(1));
        let (ms, _, _) = Self::bounds_in(&new_text, caret_line);
        let caret = new_text[..ms].chars().count();
        self.replace_with_caret(new_text, caret)
    }

    pub fn trim_leading_whitespace(&mut self, both: bool) -> bool {
        let (lines, trailing) = self.split_content_lines();
        let new_lines: Vec<String> = lines
            .iter()
            .map(|l| {
                let start = l.trim_start_matches([' ', '\t']);
                if both {
                    start.trim_end_matches([' ', '\t']).to_string()
                } else {
                    start.to_string()
                }
            })
            .collect();
        let new_text = self.join_content_lines(&new_lines, trailing);
        let caret_line = self.cursor_line.saturating_sub(1).min(new_lines.len().saturating_sub(1));
        let (ms, _, _) = Self::bounds_in(&new_text, caret_line);
        let caret = new_text[..ms].chars().count();
        self.replace_with_caret(new_text, caret)
    }

    pub fn reverse_lines(&mut self) -> bool {
        let (mut lines, trailing) = self.split_content_lines();
        if lines.is_empty() {
            return false;
        }
        let (a, b) = self.selected_char_range();
        let has_sel = b > a;
        let (first, last) = self.selected_line_range();
        let last = last.min(lines.len().saturating_sub(1));
        if has_sel && last > first {
            lines[first..=last].reverse();
        } else {
            lines.reverse();
        }
        let new_text = self.join_content_lines(&lines, trailing);
        let caret_line = self.cursor_line.saturating_sub(1).min(lines.len().saturating_sub(1));
        let (ms, _, _) = Self::bounds_in(&new_text, caret_line);
        let caret = new_text[..ms].chars().count();
        self.replace_with_caret(new_text, caret)
    }

    pub fn join_lines(&mut self) -> bool {
        let (mut lines, trailing) = self.split_content_lines();
        if lines.len() < 2 {
            return false;
        }
        let (a, b) = self.selected_char_range();
        let has_sel = b > a;
        let (sel_first, sel_last) = self.selected_line_range();
        let sel_last = sel_last.min(lines.len().saturating_sub(1));
        let (first, last) = if has_sel && sel_last > sel_first {
            (sel_first, sel_last)
        } else {
            let cur = self.cursor_line.saturating_sub(1).min(lines.len() - 1);
            if cur + 1 < lines.len() {
                (cur, cur + 1)
            } else {
                (cur.saturating_sub(1), cur)
            }
        };
        let mut joined = lines[first].trim_end().to_string();
        for line in &lines[first + 1..=last] {
            let t = line.trim();
            if !t.is_empty() {
                if !joined.is_empty() {
                    joined.push(' ');
                }
                joined.push_str(t);
            }
        }
        let col = joined.chars().count();
        lines.splice(first..=last, std::iter::once(joined));
        let new_text = self.join_content_lines(&lines, trailing);
        let (ms, _, _) = Self::bounds_in(&new_text, first);
        let caret = new_text[..ms].chars().count() + col;
        self.replace_with_caret(new_text, caret)
    }

    pub fn convert_indent(&mut self, to_spaces: bool, tab_size: usize) -> bool {
        let tab_size = tab_size.max(1);
        let (lines, trailing) = self.split_content_lines();
        let mut changed = false;
        let new_lines: Vec<String> = lines
            .iter()
            .map(|line| {
                let ws_len = line.len() - line.trim_start_matches([' ', '\t']).len();
                if ws_len == 0 {
                    return line.clone();
                }
                let ws = &line[..ws_len];
                let rest = &line[ws_len..];
                let mut col = 0usize;
                for c in ws.chars() {
                    if c == '\t' {
                        col += tab_size - (col % tab_size);
                    } else {
                        col += 1;
                    }
                }
                let converted = if to_spaces {
                    " ".repeat(col)
                } else {
                    format!("{}{}", "\t".repeat(col / tab_size), " ".repeat(col % tab_size))
                };
                if converted == ws {
                    line.clone()
                } else {
                    changed = true;
                    format!("{}{}", converted, rest)
                }
            })
            .collect();
        if !changed {
            return false;
        }
        let new_text = self.join_content_lines(&new_lines, trailing);
        let caret_line = self.cursor_line.saturating_sub(1).min(new_lines.len().saturating_sub(1));
        let (ms, _, _) = Self::bounds_in(&new_text, caret_line);
        let caret = new_text[..ms].chars().count();
        self.replace_with_caret(new_text, caret)
    }

    pub fn toggle_block_comment(&mut self, open: &str, close: &str) -> bool {
        if open.is_empty() || close.is_empty() {
            return false;
        }
        let (a, b) = self.selected_char_range();
        let sel_empty = a == b;
        let (range_start, range_end) = if sel_empty {
            let line0 = self.cursor_line.saturating_sub(1);
            let (s, e, _) = self.line_byte_bounds(line0);
            (s, e)
        } else {
            (self.char_to_byte(a), self.char_to_byte(b))
        };
        let target = self.text[range_start..range_end].to_string();
        let to = open.trim();
        let tc = close.trim();
        let trimmed = target.trim();
        let unwrap = trimmed.len() >= to.len() + tc.len()
            && trimmed.starts_with(to)
            && trimmed.ends_with(tc);
        let new_target = if unwrap {
            let lead = target.len() - target.trim_start().len();
            let trail = target.len() - target.trim_end().len();
            let core = &target[lead..target.len() - trail];
            let inner = core[to.len()..core.len() - tc.len()].trim();
            format!("{}{}{}", &target[..lead], inner, &target[target.len() - trail..])
        } else if sel_empty {
            let lead = target.len() - target.trim_start().len();
            let trail = target.len() - target.trim_end().len();
            format!(
                "{}{}{}{}{}",
                &target[..lead],
                open,
                &target[lead..target.len() - trail],
                close,
                &target[target.len() - trail..]
            )
        } else {
            format!("{}{}{}", open, target, close)
        };
        let mut new_text = String::with_capacity(self.text.len() + new_target.len());
        new_text.push_str(&self.text[..range_start]);
        new_text.push_str(&new_target);
        new_text.push_str(&self.text[range_end..]);
        let start_char = self.byte_to_char(range_start);
        let end_char = start_char + new_target.chars().count();
        if sel_empty {
            self.replace_text(new_text, end_char, None)
        } else {
            self.replace_text(new_text, end_char, Some(start_char))
        }
    }

    fn case_target_range(&self) -> Option<(usize, usize)> {
        let (a, b) = self.selected_char_range();
        if b > a {
            return Some((a, b));
        }
        let chars: Vec<char> = self.text.chars().collect();
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let mut i = self.cursor_char.min(chars.len());
        if i > 0 && (i >= chars.len() || !is_word(chars[i])) && is_word(chars[i - 1]) {
            i -= 1;
        }
        if i >= chars.len() || !is_word(chars[i]) {
            return None;
        }
        let mut s = i;
        let mut e = i;
        while s > 0 && is_word(chars[s - 1]) {
            s -= 1;
        }
        while e < chars.len() && is_word(chars[e]) {
            e += 1;
        }
        Some((s, e))
    }

    pub fn convert_case(&mut self, upper: bool) -> bool {
        self.convert_case_mode(if upper { CaseMode::Upper } else { CaseMode::Lower })
    }

    pub fn convert_case_mode(&mut self, mode: CaseMode) -> bool {
        let Some((s, e)) = self.case_target_range() else {
            return false;
        };
        let (ba, bb) = (self.char_to_byte(s), self.char_to_byte(e));
        let original = self.text[ba..bb].to_string();
        let seed = self.revision.wrapping_mul(0x9E37_79B9) ^ ((s as u64) << 16) ^ (original.len() as u64);
        let changed = apply_case(&original, mode, seed);
        if changed == original {
            return false;
        }
        let mut new_text = String::with_capacity(self.text.len());
        new_text.push_str(&self.text[..ba]);
        new_text.push_str(&changed);
        new_text.push_str(&self.text[bb..]);
        let end = s + changed.chars().count();
        let (a, b) = self.selected_char_range();
        if b > a {
            self.replace_text(new_text, end, Some(s))
        } else {
            self.replace_text(new_text, end, None)
        }
    }

    pub fn set_eol(&mut self, eol: LineEnding) -> bool {
        if self.eol == eol {
            return false;
        }
        self.eol = eol;
        self.modified = true;
        true
    }

    pub fn set_encoding(&mut self, enc: TextEncoding) -> bool {
        if self.encoding == enc {
            return false;
        }
        self.encoding = enc;
        self.modified = true;
        true
    }
}

fn apply_case(text: &str, mode: CaseMode, seed: u64) -> String {
    match mode {
        CaseMode::Upper => text.to_uppercase(),
        CaseMode::Lower => text.to_lowercase(),
        CaseMode::Proper => {
            let mut out = String::with_capacity(text.len());
            let mut new_word = true;
            for c in text.chars() {
                if c.is_alphanumeric() || c == '_' {
                    if new_word {
                        out.extend(c.to_uppercase());
                        new_word = false;
                    } else {
                        out.extend(c.to_lowercase());
                    }
                } else {
                    out.push(c);
                    new_word = true;
                }
            }
            out
        }
        CaseMode::Sentence => {
            let mut out = String::with_capacity(text.len());
            let mut start = true;
            for c in text.chars() {
                if c.is_alphabetic() {
                    if start {
                        out.extend(c.to_uppercase());
                        start = false;
                    } else {
                        out.extend(c.to_lowercase());
                    }
                } else {
                    out.push(c);
                    if matches!(c, '.' | '!' | '?' | '\n') {
                        start = true;
                    }
                }
            }
            out
        }
        CaseMode::Invert => {
            let mut out = String::with_capacity(text.len());
            for c in text.chars() {
                if c.is_uppercase() {
                    out.extend(c.to_lowercase());
                } else if c.is_lowercase() {
                    out.extend(c.to_uppercase());
                } else {
                    out.push(c);
                }
            }
            out
        }
        CaseMode::Random => {
            let mut state = if seed == 0 { 0x9E37_79B9_7F4A_7C15 } else { seed };
            let mut out = String::with_capacity(text.len());
            for c in text.chars() {
                state ^= state << 13;
                state ^= state >> 7;
                state ^= state << 17;
                if c.is_alphabetic() {
                    if state & 1 == 0 {
                        out.extend(c.to_uppercase());
                    } else {
                        out.extend(c.to_lowercase());
                    }
                } else {
                    out.push(c);
                }
            }
            out
        }
    }
}
