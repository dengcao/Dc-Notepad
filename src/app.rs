//! Dc-Notepad — application state, menus, toolbar, tabs, and action dispatch.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::config::{self, Settings};
use crate::document::{CaseMode, Document};
use crate::encoding::{self, LineEnding, TextEncoding};
use crate::i18n::{self, t, Lang, APP_NAME, APP_VERSION};
use crate::icons::{self, Icon};
use crate::search::{self, FindInFilesResult, SearchOptions};
use crate::syntax::{FunctionEntry, MatchMark, SyntaxManager, PLAIN_TEXT};
use crate::theme::{self, ThemeSpec, THEMES};
use eframe::egui::{self, Context, Key, KeyboardShortcut, Modifiers, RichText, ViewportCommand};
use std::fs;
use std::path::{Path, PathBuf};

/// Owned copy of the main window handles, used as the parent for native
/// file dialogs. Without a parent the OS opens them behind the editor.
#[derive(Clone)]
struct ParentWindow {
    window: raw_window_handle::RawWindowHandle,
    display: raw_window_handle::RawDisplayHandle,
}

impl raw_window_handle::HasWindowHandle for ParentWindow {
    fn window_handle(
        &self,
    ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
        // Safety: the raw handle is an owned copy of the live main window.
        Ok(unsafe { raw_window_handle::WindowHandle::borrow_raw(self.window) })
    }
}

impl raw_window_handle::HasDisplayHandle for ParentWindow {
    fn display_handle(
        &self,
    ) -> Result<raw_window_handle::DisplayHandle<'_>, raw_window_handle::HandleError> {
        // Safety: the raw handle is an owned copy of the live main display.
        Ok(unsafe { raw_window_handle::DisplayHandle::borrow_raw(self.display) })
    }
}

#[derive(Clone, Debug)]
pub struct FindPanel {
    pub open: bool,
    pub replace_mode: bool,
    pub find: String,
    pub replace: String,
    pub opts: SearchOptions,
    pub message: String,
    pub focus_find: bool,
}

impl Default for FindPanel {
    fn default() -> Self {
        Self {
            open: false,
            replace_mode: false,
            find: String::new(),
            replace: String::new(),
            opts: SearchOptions {
                match_case: false,
                whole_word: false,
                regex: false,
                wrap_around: true,
            },
            message: String::new(),
            focus_find: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SidebarMode {
    Explorer,
    Documents,
    Functions,
}

pub struct ExplorerState {
    pub root: Option<PathBuf>,
    pub expanded: std::collections::HashSet<PathBuf>,
    pub selected: Option<PathBuf>,
}

impl Default for ExplorerState {
    fn default() -> Self {
        Self {
            root: None,
            expanded: std::collections::HashSet::new(),
            selected: None,
        }
    }
}

pub struct SidebarState {
    pub mode: Option<SidebarMode>,
    pub last_mode: SidebarMode,
    pub explorer: ExplorerState,
}

impl Default for SidebarState {
    fn default() -> Self {
        Self {
            mode: None,
            last_mode: SidebarMode::Explorer,
            explorer: ExplorerState::default(),
        }
    }
}

pub struct FifState {
    pub open: bool,
    pub needle: String,
    pub replacement: String,
    pub directory: String,
    pub filter: String,
    pub opts: SearchOptions,
    pub result: FindInFilesResult,
    pub message: String,
    pub replace_mode: bool,
    pub results_open: bool,
}

impl Default for FifState {
    fn default() -> Self {
        Self {
            open: false,
            needle: String::new(),
            replacement: String::new(),
            directory: String::new(),
            filter: "*.txt;*.md;*.rs;*.c;*.cpp;*.h;*.py;*.js;*.ts;*.json;*.xml;*.html;*.css;*.java;*.go;*.php;*.ini;*.log".to_string(),
            opts: SearchOptions {
                match_case: false,
                whole_word: false,
                regex: false,
                wrap_around: true,
            },
            result: FindInFilesResult::default(),
            message: String::new(),
            replace_mode: false,
            results_open: false,
        }
    }
}

#[derive(Clone, Debug)]
pub struct MacroOp {
    /// Offset from the caret position where recording started (may be negative-free after clamping).
    pub start_char: i64,
    pub delete_chars: usize,
    pub insert: String,
}

#[derive(Default)]
pub struct MacroState {
    pub recording: bool,
    pub ops: Vec<MacroOp>,
    pub baseline_text: String,
    pub baseline_doc: u64,
    pub baseline_caret: usize,
}

#[derive(Clone, Copy, Debug)]
pub struct PendingClose {
    pub doc_id: u64,
    pub exit: bool,
}

#[derive(Clone, Debug)]
pub enum Action {
    New,
    Open,
    OpenFolder,
    OpenRecent(PathBuf),
    Save,
    SaveAs,
    SaveAll,
    Close,
    CloseAll,
    CloseOthers,
    CloseSaved,
    Print,
    ReloadFromDisk,
    SaveTab(usize),
    CopyFullPath(usize),
    OpenContainingFolder(usize),
    Exit,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    SelectAll,
    DuplicateLine,
    DeleteLine,
    MoveLineUp,
    MoveLineDown,
    ToggleComment,
    ToggleBlockComment,
    TrimTrailing,
    TrimLeading,
    TrimBoth,
    SortLines,
    SortLinesDesc,
    RemoveDuplicateLines,
    RemoveConsecutiveDuplicates,
    RemoveEmptyLines(bool),
    JoinLines,
    ReverseLines,
    ConvertIndent(bool),
    CaseMode(CaseMode),
    Upper,
    Lower,
    InsertDateTime,
    Find,
    Replace,
    FindNext,
    FindPrev,
    CountMatches,
    GotoLine,
    GotoMatchingBrace,
    FindInFiles,
    ToggleBookmark,
    NextBookmark,
    PrevBookmark,
    SetSidebar(SidebarMode),
    ToggleSidebar,
    ToggleWrap,
    ToggleAllChars,
    ToggleIndentGuide,
    ToggleDocMap,
    ToggleMonitoring,
    ToggleSyncV,
    ToggleSyncH,
    ToggleBracketMatch,
    PluginBase64(bool),
    PluginUrl(bool),
    ToggleToolbar,
    ToggleStatusBar,
    ZoomIn,
    ZoomOut,
    ZoomReset,
    ToggleFullscreen,
    ToggleAlwaysOnTop,
    SetTheme(&'static str),
    SetEncoding(TextEncoding),
    SetEol(LineEnding),
    SetSyntax(String),
    ToggleLanguage,
    SetLang(Lang),
    ShowAbout,
    ShowPrefs,
    Run,
    WordCount,
    ToggleMacroRecord,
    PlayMacro,
    SaveMacro,
    ClearMacro,
    SwitchTo(usize),
    NextTab,
    PrevTab,
}

pub struct DcNotepad {
    pub settings: Settings,
    pub theme: ThemeSpec,
    pub syntax: SyntaxManager,
    pub docs: Vec<Document>,
    pub active: usize,
    pub next_doc_id: u64,
    pub next_untitled: usize,
    pub style_theme: Option<String>,
    pub show_about: bool,
    pub show_prefs: bool,
    pub prefs_tab: usize,
    pub prefs_lang: Option<Lang>,
    pub prefs_theme: Option<String>,
    pub show_goto: bool,
    pub goto_input: String,
    pub goto_focus: bool,
    pub show_run: bool,
    pub run_input: String,
    pub run_focus: bool,
    pub run_output: String,
    pub run_status: String,
    pub run_open: bool,
    pub show_word_count: bool,
    pub find_panel: FindPanel,
    pub current_match: Option<(usize, usize)>,
    pub fif: FifState,
    pub pending_close: Option<PendingClose>,
    pub allow_exit: bool,
    pub sidebar: SidebarState,
    pub function_cache: Option<(u64, u64, Vec<FunctionEntry>)>,
    pub macro_state: MacroState,
    pub status_message: String,
    pub status_until: f64,
    pub fullscreen: bool,
    pub first_frame: bool,
    pub last_clock: f64,
    pub last_monitor_check: f64,
    pub window_title: String,
    pub icon_tex: icons::IconTextures,
    parent_window: Option<ParentWindow>,
}

impl DcNotepad {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        theme::install_fonts(&cc.egui_ctx);
        let settings = config::load_settings();
        let theme = theme::theme_by_id(&settings.theme);
        theme::apply_style(&cc.egui_ctx, &theme);
        let syntax = SyntaxManager::new();
        let mut app = Self {
            style_theme: Some(theme.id.to_string()),
            settings,
            theme,
            syntax,
            docs: Vec::new(),
            active: 0,
            next_doc_id: 1,
            next_untitled: 1,
            show_about: false,
            show_prefs: false,
            prefs_tab: 0,
            prefs_lang: None,
            prefs_theme: None,
            show_goto: false,
            goto_input: String::new(),
            goto_focus: false,
            show_run: false,
            run_input: String::new(),
            run_focus: false,
            run_output: String::new(),
            run_status: String::new(),
            run_open: false,
            show_word_count: false,
            find_panel: FindPanel::default(),
            current_match: None,
            fif: FifState::default(),
            pending_close: None,
            allow_exit: false,
            sidebar: SidebarState::default(),
            function_cache: None,
            macro_state: MacroState::default(),
            status_message: String::new(),
            status_until: 0.0,
            fullscreen: false,
            first_frame: true,
            last_clock: 0.0,
            last_monitor_check: 0.0,
            window_title: String::new(),
            icon_tex: icons::IconTextures::load(&cc.egui_ctx),
            parent_window: None,
        };
        if app.settings.restore_session {
            app.restore_session();
        }
        app.open_cli_args();
        if app.docs.is_empty() {
            app.new_document();
        }
        app.active = app.active.min(app.docs.len().saturating_sub(1));
        app
    }

    fn file_dialog(&self) -> rfd::FileDialog {
        let dialog = rfd::FileDialog::new();
        match &self.parent_window {
            Some(parent) => dialog.set_parent(parent),
            None => dialog,
        }
    }

    fn restore_session(&mut self) {
        let Some(session) = config::load_session() else {
            return;
        };
        let backups = config::backups_dir();
        for entry in session.docs {
            let backup_text = entry
                .backup
                .as_ref()
                .and_then(|name| fs::read_to_string(backups.join(name)).ok());
            let mut doc = if let Some(path_str) = &entry.path {
                let path = PathBuf::from(path_str);
                if !path.exists() {
                    continue;
                }
                let syntax = &self.syntax;
                match Document::from_path(
                    self.next_doc_id,
                    &path,
                    &|p| syntax.detect_by_path(p),
                    &|line| syntax.detect_by_first_line(line),
                ) {
                    Ok(mut d) => {
                        d.syntax = syntax.normalize_name(&entry.syntax);
                        d.encoding = entry.encoding;
                        d.eol = entry.eol;
                        if let Some(text) = backup_text {
                            d.text = encoding::normalize_newlines(&text);
                            d.last_committed_text = d.text.clone();
                            d.modified = true;
                            d.invalidate_highlight();
                        }
                        d
                    }
                    Err(_) => continue,
                }
            } else {
                let Some(text) = backup_text else {
                    continue;
                };
                let mut d = Document::new_untitled(self.next_doc_id, self.next_untitled);
                self.next_untitled += 1;
                d.title = entry.title.clone();
                d.text = encoding::normalize_newlines(&text);
                d.last_committed_text = d.text.clone();
                d.syntax = self.syntax.normalize_name(&entry.syntax);
                d.encoding = entry.encoding;
                d.eol = entry.eol;
                d.modified = true;
                d.invalidate_highlight();
                d
            };
            doc.update_cursor_metrics();
            self.next_doc_id += 1;
            self.docs.push(doc);
        }
        self.active = session.active.min(self.docs.len().saturating_sub(1));
    }

    fn open_cli_args(&mut self) {
        let args: Vec<String> = std::env::args().skip(1).filter(|a| !a.starts_with("--")).collect();
        for arg in args {
            let path = PathBuf::from(&arg);
            if path.exists() {
                self.open_path(path, None);
            }
        }
    }

    pub fn lang(&self) -> Lang {
        self.settings.lang
    }

    pub fn toast(&mut self, msg: impl Into<String>, now: f64) {
        self.status_message = msg.into();
        self.status_until = now + 3.5;
    }

    pub fn save_settings(&self) {
        config::save_settings(&self.settings);
    }

    pub fn ensure_style(&mut self, ctx: &Context) {
        if self.style_theme.as_deref() != Some(self.theme.id) {
            theme::apply_style(ctx, &self.theme);
            self.style_theme = Some(self.theme.id.to_string());
        }
        let top = self.settings.always_on_top;
        ctx.send_viewport_cmd(ViewportCommand::WindowLevel(if top {
            egui::WindowLevel::AlwaysOnTop
        } else {
            egui::WindowLevel::Normal
        }));
    }

    pub fn invalidate_all_highlight(&mut self) {
        for d in &mut self.docs {
            d.invalidate_highlight();
        }
        self.current_match = None;
    }

    pub fn invalidate_active_highlight(&mut self) {
        if let Some(d) = self.docs.get_mut(self.active) {
            d.invalidate_highlight();
        }
    }

    pub fn active_doc(&self) -> Option<&Document> {
        self.docs.get(self.active)
    }

    pub fn active_doc_mut(&mut self) -> Option<&mut Document> {
        self.docs.get_mut(self.active)
    }

    pub fn active_id(&self) -> u64 {
        self.docs.get(self.active).map(|d| d.id).unwrap_or(0)
    }

    pub fn display_title(&self, doc: &Document, lang: Lang) -> String {
        if doc.path.is_none() && doc.title.starts_with("new ") {
            format!("{} {}", t(lang, "新文件", "new"), &doc.title[4..])
        } else {
            doc.title.clone()
        }
    }

    pub fn new_document(&mut self) {
        let id = self.next_doc_id;
        self.next_doc_id += 1;
        let mut doc = Document::new_untitled(id, self.next_untitled);
        doc.pending_selection = Some((0, 0));
        self.next_untitled += 1;
        self.docs.push(doc);
        self.active = self.docs.len() - 1;
        self.current_match = None;
        self.sidebar.explorer.selected = None;
    }

    pub fn open_dialog(&mut self, now: f64) {
        let mut dialog = self.file_dialog().add_filter(
            t(self.lang(), "所有文件", "All files"),
            &["*"],
        );
        if let Some(dir) = &self.settings.last_dir {
            if Path::new(dir).is_dir() {
                dialog = dialog.set_directory(dir);
            }
        }
        if let Some(files) = dialog.pick_files() {
            for path in files {
                self.open_path(path, None);
            }
        }
        let _ = now;
    }

    pub fn open_path(&mut self, path: PathBuf, line: Option<usize>) {
        let canonical = fs::canonicalize(&path).unwrap_or_else(|_| path.clone());
        if let Some(idx) = self.docs.iter().position(|d| {
            d.path
                .as_ref()
                .map(|p| fs::canonicalize(p).unwrap_or_else(|_| p.clone()) == canonical)
                .unwrap_or(false)
        }) {
            self.switch_to(idx);
            if let Some(l) = line {
                self.goto_line_in_doc(l);
            }
            return;
        }
        let mut doc = if path.exists() {
            let syntax = &self.syntax;
            match Document::from_path(
                self.next_doc_id,
                &path,
                &|p| syntax.detect_by_path(p),
                &|l| syntax.detect_by_first_line(l),
            ) {
                Ok(d) => d,
                Err(e) => {
                    let now = self.last_clock;
                    self.toast(e, now);
                    return;
                }
            }
        } else {
            let syntax = &self.syntax;
            let syn = syntax.detect_by_path(&path);
            let title = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("untitled")
                .to_string();
            let mut d = Document::from_bytes(self.next_doc_id, Some(path.clone()), &[], None, &|_p| {
                syn.clone()
            });
            d.title = title;
            d.syntax = syn;
            d
        };
        self.next_doc_id += 1;
        doc.disk_mtime = file_mtime(&path);
        if let Some(parent) = path.parent() {
            if parent.is_dir() {
                self.settings.last_dir = Some(parent.display().to_string());
            }
        }
        self.settings.touch_recent(&path.display().to_string());
        self.save_settings();
        self.docs.push(doc);
        self.active = self.docs.len() - 1;
        self.current_match = None;
        self.function_cache = None;
        if let Some(l) = line {
            self.goto_line_in_doc(l);
        }
        self.invalidate_active_highlight();
    }

    pub fn open_folder_dialog(&mut self) {
        let mut dialog = self.file_dialog();
        if let Some(dir) = &self.settings.last_dir {
            if Path::new(dir).is_dir() {
                dialog = dialog.set_directory(dir);
            }
        }
        if let Some(dir) = dialog.pick_folder() {
            self.sidebar.explorer.root = Some(dir);
            self.sidebar.explorer.expanded.clear();
            self.sidebar.last_mode = SidebarMode::Explorer;
            self.sidebar.mode = Some(SidebarMode::Explorer);
        }
    }

    fn write_doc(&mut self, idx: usize, path: &Path, force_save_as: bool, now: f64) -> bool {
        let Some(doc) = self.docs.get(idx) else {
            return false;
        };
        let text_with_eol = encoding::apply_line_ending(&doc.text, doc.eol);
        let (bytes, had_errors) = doc.encoding.encode(&text_with_eol);
        if let Err(e) = fs::write(path, &bytes) {
            let msg = format!(
                "{} {}: {}",
                t(self.lang(), "保存失败", "Save failed"),
                path.display(),
                e
            );
            self.toast(msg, now);
            return false;
        }
        let title = path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("untitled")
            .to_string();
        let enc = doc.encoding;
        let eol = doc.eol;
        let mt = file_mtime(path);
        if let Some(doc) = self.docs.get_mut(idx) {
            doc.mark_saved(Some(path.to_path_buf()), Some(title), enc, eol);
            doc.disk_mtime = mt;
        }
        if let Some(parent) = path.parent() {
            self.settings.last_dir = Some(parent.display().to_string());
        }
        self.settings.touch_recent(&path.display().to_string());
        self.save_settings();
        let mut msg = format!(
            "{} {}",
            t(self.lang(), "已保存", "Saved"),
            path.display()
        );
        if had_errors {
            msg.push_str(t(
                self.lang(),
                "（部分字符无法用当前编码表示，已替换）",
                " (some characters could not be represented and were replaced)",
            ));
        }
        self.toast(msg, now);
        let _ = force_save_as;
        true
    }

    pub fn save_doc(&mut self, idx: usize, force_as: bool, now: f64) -> bool {
        let Some(doc) = self.docs.get(idx) else {
            return false;
        };
        if doc.read_only && !force_as {
            let id = doc.id;
            let lang = self.lang();
            self.toast(t(lang, "文档为只读，请另存为", "Document is read-only, use Save As"), now);
            let _ = id;
            return self.save_doc_as(idx, now);
        }
        if force_as || doc.path.is_none() {
            return self.save_doc_as(idx, now);
        }
        let path = doc.path.clone().unwrap();
        self.write_doc(idx, &path, false, now)
    }

    pub fn save_doc_as(&mut self, idx: usize, now: f64) -> bool {
        let Some(doc) = self.docs.get(idx) else {
            return false;
        };
        let mut dialog = self.file_dialog().set_file_name(&doc.title);
        if let Some(p) = &doc.path {
            if let Some(parent) = p.parent() {
                dialog = dialog.set_directory(parent);
            }
        } else if let Some(dir) = &self.settings.last_dir {
            if Path::new(dir).is_dir() {
                dialog = dialog.set_directory(dir);
            }
        }
        let Some(path) = dialog.save_file() else {
            return false;
        };
        self.write_doc(idx, &path, true, now)
    }

    pub fn save_all(&mut self, now: f64) -> bool {
        let indices: Vec<usize> = self
            .docs
            .iter()
            .enumerate()
            .filter(|(_, d)| d.modified)
            .map(|(i, _)| i)
            .collect();
        for idx in indices {
            if !self.save_doc(idx, false, now) {
                return false;
            }
        }
        true
    }

    pub fn switch_to(&mut self, idx: usize) {
        if idx >= self.docs.len() || idx == self.active {
            return;
        }
        self.active = idx;
        self.current_match = None;
        self.invalidate_active_highlight();
        if let Some(d) = self.docs.get_mut(idx) {
            d.pending_selection = Some((d.cursor_char, d.sel_anchor));
        }
    }

    pub fn close_doc_by_index(&mut self, idx: usize) {
        if idx >= self.docs.len() {
            return;
        }
        self.docs.remove(idx);
        self.function_cache = None;
        self.current_match = None;
        if self.docs.is_empty() {
            self.new_document();
        } else if self.active > idx {
            self.active -= 1;
        } else if self.active >= self.docs.len() {
            self.active = self.docs.len() - 1;
        }
        self.invalidate_active_highlight();
        if let Some(d) = self.docs.get_mut(self.active) {
            d.pending_selection = Some((d.cursor_char, d.sel_anchor));
        }
    }

    pub fn request_close(&mut self, idx: usize, now: f64) {
        let Some(doc) = self.docs.get(idx) else {
            return;
        };
        if doc.modified {
            self.pending_close = Some(PendingClose {
                doc_id: doc.id,
                exit: false,
            });
        } else {
            self.close_doc_by_index(idx);
        }
        let _ = now;
    }

    pub fn request_close_all(&mut self, now: f64) {
        let dirty = self.docs.iter().find(|d| d.modified).map(|d| d.id);
        if let Some(doc_id) = dirty {
            self.pending_close = Some(PendingClose { doc_id, exit: true });
        } else {
            for idx in (0..self.docs.len()).rev() {
                self.close_doc_by_index(idx);
            }
        }
        let _ = now;
    }

    pub fn request_exit(&mut self, now: f64) {
        let dirty = self.docs.iter().any(|d| d.modified);
        if dirty {
            self.pending_close = Some(PendingClose {
                doc_id: u64::MAX,
                exit: true,
            });
        } else {
            self.save_session_state();
            self.allow_exit = true;
            let _ = now;
            // Viewport close is sent by the caller with a context.
        }
    }

    pub fn do_actual_exit(&mut self, ctx: &Context) {
        let dirty = self.docs.iter().any(|d| d.modified);
        if dirty {
            self.pending_close = Some(PendingClose {
                doc_id: u64::MAX,
                exit: true,
            });
        } else {
            self.save_session_state();
            self.allow_exit = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        }
    }

    pub fn confirm_close_save(&mut self, ctx: &Context, now: f64) {
        let Some(pc) = self.pending_close else {
            return;
        };
        if pc.exit {
            let ids: Vec<u64> = self
                .docs
                .iter()
                .filter(|d| d.modified)
                .map(|d| d.id)
                .collect();
            for id in ids {
                let Some(idx) = self.docs.iter().position(|d| d.id == id) else {
                    continue;
                };
                if !self.save_doc(idx, false, now) {
                    self.pending_close = Some(PendingClose { doc_id: u64::MAX, exit: true });
                    return;
                }
            }
            self.pending_close = None;
            self.save_session_state();
            self.allow_exit = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else {
            let Some(idx) = self.docs.iter().position(|d| d.id == pc.doc_id) else {
                self.pending_close = None;
                return;
            };
            if self.save_doc(idx, false, now) {
                self.pending_close = None;
                self.close_doc_by_index(idx);
            }
        }
    }

    pub fn confirm_close_discard(&mut self, ctx: &Context) {
        let Some(pc) = self.pending_close else {
            return;
        };
        if pc.exit {
            for d in &mut self.docs {
                d.modified = false;
            }
            self.pending_close = None;
            self.save_session_state();
            self.allow_exit = true;
            ctx.send_viewport_cmd(ViewportCommand::Close);
        } else {
            if let Some(idx) = self.docs.iter().position(|d| d.id == pc.doc_id) {
                self.docs[idx].modified = false;
                self.pending_close = None;
                self.close_doc_by_index(idx);
            } else {
                self.pending_close = None;
            }
        }
    }

    pub fn save_session_state(&mut self) {
        let backups = config::backups_dir();
        let _ = fs::create_dir_all(&backups);
        let mut docs = Vec::new();
        for doc in &mut self.docs {
            doc.commit_now();
            let mut backup = None;
            if doc.modified {
                let name = format!("doc_{}.bak", doc.id);
                if fs::write(backups.join(&name), doc.text.as_bytes()).is_ok() {
                    backup = Some(name);
                }
            }
            docs.push(config::SessionDoc {
                path: doc.path.as_ref().map(|p| p.display().to_string()),
                title: doc.title.clone(),
                backup,
                encoding: doc.encoding,
                eol: doc.eol,
                syntax: doc.syntax.clone(),
            });
        }
        config::save_session(&config::SessionFile {
            docs,
            active: self.active,
        });
    }

    pub fn handle_close_request(&mut self, ctx: &Context) {
        let requested = ctx.input(|i| i.viewport().close_requested());
        if !requested {
            return;
        }
        if self.allow_exit {
            self.save_session_state();
            return;
        }
        let dirty = self.docs.iter().any(|d| d.modified);
        if dirty {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.pending_close = Some(PendingClose {
                doc_id: u64::MAX,
                exit: true,
            });
        } else {
            self.save_session_state();
        }
    }

    pub fn reload_active_from_disk(&mut self, now: f64) {
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        let Some(path) = doc.path.clone() else {
            self.toast(t(self.lang(), "尚未保存的文件无法重新载入", "Unsaved document cannot be reloaded"), now);
            return;
        };
        match fs::read(&path) {
            Ok(bytes) => {
                let (raw, enc) = TextEncoding::decode(&bytes);
                let eol = encoding::detect_line_ending(&raw)
                    .unwrap_or_else(LineEnding::default_for_os);
                let text = encoding::normalize_newlines(&raw);
                doc.load_disk_text(text, enc, eol);
                doc.disk_mtime = file_mtime(&path);
                self.toast(t(self.lang(), "已从磁盘重新载入", "Reloaded from disk"), now);
            }
            Err(e) => {
                self.toast(format!("{}: {}", t(self.lang(), "载入失败", "Reload failed"), e), now);
            }
        }
    }

    pub fn goto_line_in_doc(&mut self, line_1based: usize) {
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        let total = doc.line_count();
        let line = line_1based.clamp(1, total);
        let line_idx0 = line - 1;
        let ch = doc.line_start_char(line_idx0);
        doc.pending_selection = Some((ch, ch));
        doc.pending_scroll_line = Some(line_idx0);
        doc.cursor_char = ch;
        doc.sel_anchor = ch;
        doc.update_cursor_metrics();
    }

    pub fn toggle_block_comment(&mut self, now: f64) {
        let Some(syntax) = self.active_doc().map(|d| d.syntax.clone()) else {
            return;
        };
        let Some((open, close)) = Document::block_comment_tokens(&syntax) else {
            self.toast(
                t(
                    self.lang(),
                    "当前语言不支持块注释",
                    "Block comment is not available for this syntax",
                ),
                now,
            );
            return;
        };
        if let Some(doc) = self.docs.get_mut(self.active) {
            doc.toggle_block_comment(open, close);
        }
    }

    pub fn goto_matching_brace(&mut self, now: f64) {
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        let pos = doc.cursor_char;
        let Some((open, close)) = doc.matching_bracket(pos) else {
            self.toast(
                t(self.lang(), "光标处没有匹配的括号", "No matching bracket at caret"),
                now,
            );
            return;
        };
        let target = if pos == open {
            close
        } else if pos == close {
            open
        } else if pos > 0 && pos - 1 == open {
            close
        } else if pos > 0 && pos - 1 == close {
            open
        } else {
            close
        };
        let doc = &mut self.docs[self.active];
        let (line, _) = doc.line_col_at(target);
        doc.pending_selection = Some((target, target));
        doc.pending_scroll_line = Some(line.saturating_sub(1));
        doc.cursor_char = target;
        doc.sel_anchor = target;
        doc.update_cursor_metrics();
    }

    pub fn count_matches(&mut self, now: f64) {
        let needle = self.find_panel.find.clone();
        let opts = self.find_panel.opts.clone();
        if needle.is_empty() {
            let msg = t(self.lang(), "请输入查找内容", "Enter text to find").to_string();
            self.find_panel.message = msg.clone();
            if !self.find_panel.open {
                self.toast(msg, now);
            }
            return;
        }
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        let msg = match search::find_all(&doc.text, &needle, &opts) {
            Ok(hits) => format!("{}: {}", t(self.lang(), "计数", "Count"), hits.len()),
            Err(e) => format!("{}: {}", t(self.lang(), "正则错误", "Regex error"), e),
        };
        self.find_panel.message = msg.clone();
        if !self.find_panel.open {
            self.toast(msg, now);
        }
    }

    // ----------------------------------------------------------------- search & replace

    pub fn open_find_panel(&mut self, replace: bool) {
        self.find_panel.open = true;
        self.find_panel.replace_mode = replace;
        self.find_panel.focus_find = true;
        self.find_panel.message.clear();
        if let Some(doc) = self.docs.get(self.active) {
            let (a, b) = doc.selected_char_range();
            if b > a {
                let sel = doc.selected_text();
                if !sel.contains('\n') && sel.len() <= 512 {
                    self.find_panel.find = sel.to_string();
                }
            }
        }
        self.invalidate_active_highlight();
    }

    pub fn search_next(&mut self, forward: bool, now: f64) {
        let needle = self.find_panel.find.clone();
        let opts = self.find_panel.opts.clone();
        if needle.is_empty() {
            self.open_find_panel(false);
            let _ = now;
            return;
        }
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        let (sel_start, sel_end) = doc.selected_char_range();
        let from_char = if forward {
            if doc.sel_chars > 0 { sel_end } else { doc.cursor_char }
        } else if doc.sel_chars > 0 {
            sel_start
        } else {
            doc.cursor_char
        };
        let from_byte = doc.char_to_byte(from_char);
        match search::find_next(&doc.text, &needle, &opts, from_byte, forward) {
            Ok(Some((s, e))) => {
                let sc = doc.byte_to_char(s);
                let ec = doc.byte_to_char(e);
                doc.pending_selection = Some(if forward { (ec, sc) } else { (sc, ec) });
                doc.cursor_char = if forward { ec } else { sc };
                doc.sel_anchor = if forward { sc } else { ec };
                let (line, _) = doc.line_col_at(if forward { ec } else { sc });
                doc.pending_scroll_line = Some(line.saturating_sub(1));
                doc.update_cursor_metrics();
                self.current_match = Some((s, e));
                self.find_panel.message = format!("{}: {}", t(self.lang(), "匹配", "Match"), line);
                self.invalidate_active_highlight();
            }
            Ok(None) => {
                self.find_panel.message = t(self.lang(), "未找到匹配项", "No matches found").to_string();
            }
            Err(e) => {
                self.find_panel.message = format!("{}: {}", t(self.lang(), "正则错误", "Regex error"), e);
            }
        }
    }

    pub fn replace_all_clicked(&mut self, now: f64) {
        let needle = self.find_panel.find.clone();
        let replacement = self.find_panel.replace.clone();
        let opts = self.find_panel.opts.clone();
        if needle.is_empty() {
            return;
        }
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        match search::replace_all(&doc.text, &needle, &replacement, &opts) {
            Ok((new_text, count)) => {
                if count > 0 {
                    let caret = doc.cursor_char.min(new_text.chars().count());
                    doc.replace_text(new_text, caret, None);
                    self.current_match = None;
                    self.invalidate_active_highlight();
                    let msg = format!("{} {}", t(self.lang(), "已替换", "Replaced"), count);
                    self.find_panel.message = msg.clone();
                    self.toast(msg, now);
                } else {
                    self.find_panel.message = t(self.lang(), "未找到匹配项", "No matches found").to_string();
                }
            }
            Err(e) => {
                self.find_panel.message = format!("{}: {}", t(self.lang(), "正则错误", "Regex error"), e);
            }
        }
    }

    pub fn replace_one_clicked(&mut self, now: f64) {
        let needle = self.find_panel.find.clone();
        let replacement = self.find_panel.replace.clone();
        let opts = self.find_panel.opts.clone();
        if needle.is_empty() {
            return;
        }
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        let (start, end) = match self.current_match {
            Some((s, e)) if e <= doc.text.len() && s < e => (s, e),
            _ => {
                let from = doc.char_to_byte(doc.cursor_char);
                match search::find_next(&doc.text, &needle, &opts, from, true) {
                    Ok(Some(hit)) => hit,
                    _ => {
                        self.find_panel.message = t(self.lang(), "未找到匹配项", "No matches found").to_string();
                        return;
                    }
                }
            }
        };
        match search::replace_range(&doc.text, start, end, &needle, &replacement, &opts) {
            Ok(new_text) => {
                let sc = doc.byte_to_char(start);
                let old_char_len = doc.text.chars().count();
                let added = new_text.chars().count().saturating_sub(old_char_len) as isize;
                let old_match_chars = doc.byte_to_char(end).saturating_sub(sc) as isize;
                let caret_delta = (old_match_chars + added).max(0) as usize;
                let caret = (sc + caret_delta).min(new_text.chars().count());
                let changed = doc.replace_text(new_text, caret, None);
                if changed {
                    self.invalidate_active_highlight();
                }
                self.current_match = None;
                self.search_next(true, now);
            }
            Err(e) => {
                self.find_panel.message = format!("{}: {}", t(self.lang(), "替换失败", "Replace failed"), e);
            }
        }
    }

    pub fn build_match_marks(&self, doc: &Document) -> Vec<MatchMark> {
        let fp = &self.find_panel;
        let mut marks = Vec::new();
        if self.settings.bracket_match {
            if let Some((open, close)) = doc.matching_bracket(doc.cursor_char) {
                let brace = ThemeSpec::c(self.theme.brace_highlight);
                let os = doc.char_to_byte(open);
                let oe = doc.char_to_byte(open + 1);
                let cs = doc.char_to_byte(close);
                let ce = doc.char_to_byte(close + 1);
                marks.push(MatchMark { start: os, end: oe, bg: None, fg: Some(brace), bold: true });
                marks.push(MatchMark { start: cs, end: ce, bg: None, fg: Some(brace), bold: true });
            }
        }
        if fp.open && !fp.find.is_empty() {
            if let Ok(hits) = search::find_all(&doc.text, &fp.find, &fp.opts) {
                for (s, e) in hits {
                    if let Some((cs, ce)) = self.current_match {
                        if s < ce && e > cs {
                            continue;
                        }
                    }
                    marks.push(MatchMark {
                        start: s,
                        end: e,
                        bg: Some(ThemeSpec::c(self.theme.match_bg)),
                        fg: None,
                        bold: false,
                    });
                }
            }
        }
        if let Some((cs, ce)) = self.current_match {
            if cs < ce && ce <= doc.text.len() {
                marks.push(MatchMark {
                    start: cs,
                    end: ce,
                    bg: Some(ThemeSpec::c(self.theme.match_active_bg)),
                    fg: Some(ThemeSpec::c(self.theme.match_active_fg)),
                    bold: false,
                });
            }
        }
        marks.sort_by_key(|m| m.start);
        marks
    }

    pub fn run_find_in_files(&mut self) {
        let dir = PathBuf::from(self.fif.directory.trim());
        if self.fif.directory.trim().is_empty() {
            self.fif.message = t(self.lang(), "请选择要搜索的目录", "Please choose a folder to search").to_string();
            return;
        }
        self.fif.result = search::find_in_files(&dir, &self.fif.needle, &self.fif.opts, &self.fif.filter);
        if let Some(err) = &self.fif.result.error {
            self.fif.message = format!("{}: {}", t(self.lang(), "错误", "Error"), err);
        } else {
            self.fif.results_open = true;
            self.fif.message = format!(
                "{} {} / {} {} / {} {}",
                t(self.lang(), "匹配", "Hits"),
                self.fif.result.hits.len(),
                t(self.lang(), "文件", "files"),
                self.fif.result.files_matched,
                t(self.lang(), "已扫描", "scanned"),
                self.fif.result.files_scanned
            );
            if self.fif.result.truncated {
                self.fif.message.push_str(t(self.lang(), "（结果过多已截断）", " (truncated)"));
            }
        }
    }

    pub fn run_replace_in_files(&mut self) {
        let dir = PathBuf::from(self.fif.directory.trim());
        let lang = self.lang();
        match search::replace_in_files(&dir, &self.fif.needle, &self.fif.replacement, &self.fif.opts, &self.fif.filter) {
            Ok((files, count)) => {
                self.fif.message = format!(
                    "{} {} / {} {}",
                    t(lang, "已替换", "Replaced"),
                    count,
                    t(lang, "文件", "files"),
                    files
                );
                self.run_find_in_files();
            }
            Err(e) => {
                self.fif.message = format!("{}: {}", t(lang, "替换失败", "Replace failed"), e);
            }
        }
    }

    pub fn execute_run_command(&mut self) {
        let raw_cmd = self.run_input.trim().to_string();
        if raw_cmd.is_empty() {
            return;
        }
        let (full_path, cur_dir, file_name, name_part, ext_part, cur_word, cur_line, cur_col) =
            match self.docs.get(self.active) {
                Some(doc) => {
                    let full = doc
                        .path
                        .as_ref()
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    let dir = doc
                        .path
                        .as_ref()
                        .and_then(|p| p.parent())
                        .map(|p| p.display().to_string())
                        .unwrap_or_default();
                    let fname = doc
                        .path
                        .as_ref()
                        .and_then(|p| p.file_name())
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    let np = doc
                        .path
                        .as_ref()
                        .and_then(|p| p.file_stem())
                        .and_then(|n| n.to_str())
                        .unwrap_or("")
                        .to_string();
                    let ep = doc
                        .path
                        .as_ref()
                        .and_then(|p| p.extension())
                        .and_then(|n| n.to_str())
                        .map(|e| format!(".{}", e))
                        .unwrap_or_default();
                    let word = doc
                        .selected_text()
                        .chars()
                        .filter(|c| c.is_alphanumeric() || *c == '_')
                        .take(256)
                        .collect::<String>();
                    (
                        full,
                        dir,
                        fname,
                        np,
                        ep,
                        word,
                        doc.cursor_line.to_string(),
                        doc.cursor_col.to_string(),
                    )
                }
                None => Default::default(),
            };
        let mut cmd = raw_cmd.clone();
        for (key, val) in [
            ("FULL_CURRENT_PATH", full_path.as_str()),
            ("CURRENT_DIRECTORY", cur_dir.as_str()),
            ("FILE_NAME", file_name.as_str()),
            ("NAME_PART", name_part.as_str()),
            ("EXT_PART", ext_part.as_str()),
            ("CURRENT_WORD", cur_word.as_str()),
            ("CURRENT_LINE", cur_line.as_str()),
            ("CURRENT_COLUMN", cur_col.as_str()),
        ] {
            cmd = cmd.replace(&format!("$({})", key), val);
        }
        self.settings.run_history.retain(|c| c != &raw_cmd);
        self.settings.run_history.insert(0, raw_cmd);
        self.settings.run_history.truncate(20);
        self.save_settings();
        let mut command;
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command = std::process::Command::new("cmd");
            command.arg("/C");
            // Pass the command line verbatim so nested `cmd /c ...` and quoted paths
            // are parsed the same way as typing at a prompt.
            let line = if cmd.starts_with('"') {
                format!("\"{}\"", cmd)
            } else {
                cmd.clone()
            };
            command.raw_arg(line);
            command.creation_flags(0x0800_0000);
        }
        #[cfg(not(windows))]
        {
            command = std::process::Command::new("sh");
            command.args(["-c", &cmd]);
        }
        if let Some(doc) = self.docs.get(self.active) {
            if let Some(parent) = doc.path.as_ref().and_then(|p| p.parent()) {
                if parent.is_dir() {
                    command.current_dir(parent);
                }
            }
        }
        match command.output() {
            Ok(out) => {
                let mut text = String::from_utf8_lossy(&out.stdout).into_owned();
                let err = String::from_utf8_lossy(&out.stderr);
                if !err.is_empty() {
                    if !text.is_empty() && !text.ends_with('\n') {
                        text.push('\n');
                    }
                    text.push_str(&err);
                }
                self.run_output = text;
                self.run_status = format!(
                    "{}: {}",
                    t(self.lang(), "退出代码", "Exit code"),
                    out.status.code().unwrap_or(-1)
                );
                self.run_open = true;
            }
            Err(e) => {
                self.run_output = format!("{}: {}", t(self.lang(), "执行失败", "Failed to run"), e);
                self.run_status.clear();
                self.run_open = true;
            }
        }
    }

    pub fn set_language(&mut self, lang: Lang) {
        self.settings.lang = lang;
        self.save_settings();
    }

    pub fn set_theme(&mut self, id: &'static str) {
        self.theme = theme::theme_by_id(id);
        self.settings.theme = self.theme.id.to_string();
        self.style_theme = None;
        self.invalidate_all_highlight();
        self.save_settings();
    }

    pub fn zoom_by(&mut self, delta: f32, now: f64) {
        let next = (self.settings.editor_font_size + delta).clamp(8.0, 48.0);
        if (next - self.settings.editor_font_size).abs() > f32::EPSILON {
            self.settings.editor_font_size = next;
            self.invalidate_all_highlight();
            self.save_settings();
            self.toast(format!("{}: {:.0}pt", t(self.lang(), "字号", "Font size"), next), now);
        }
    }

    // ----------------------------------------------------------------- macro

    pub fn toggle_macro_record(&mut self, now: f64) {
        if self.macro_state.recording {
            self.macro_state.recording = false;
            self.toast(
                format!("{} {} {}", t(self.lang(), "宏录制完成，共", "Macro recorded:"), self.macro_state.ops.len(), t(self.lang(), "步", "steps")),
                now,
            );
        } else if let Some(doc) = self.docs.get(self.active) {
            self.macro_state.recording = true;
            self.macro_state.ops.clear();
            self.macro_state.baseline_doc = doc.id;
            self.macro_state.baseline_text = doc.text.clone();
            self.macro_state.baseline_caret = doc.cursor_char.min(doc.char_len());
            self.toast(t(self.lang(), "开始录制宏", "Macro recording started"), now);
        }
    }

    pub fn update_macro_recording(&mut self) {
        let m = &mut self.macro_state;
        if !m.recording {
            return;
        }
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        if doc.id != m.baseline_doc || doc.text == m.baseline_text {
            return;
        }
        let old: Vec<char> = m.baseline_text.chars().collect();
        let new: Vec<char> = doc.text.chars().collect();
        let mut prefix = 0usize;
        while prefix < old.len() && prefix < new.len() && old[prefix] == new[prefix] {
            prefix += 1;
        }
        let mut suffix = 0usize;
        while suffix < old.len() - prefix
            && suffix < new.len() - prefix
            && old[old.len() - 1 - suffix] == new[new.len() - 1 - suffix]
        {
            suffix += 1;
        }
        let insert: String = new[prefix..new.len() - suffix].iter().collect();
        let delete_chars = old.len() - prefix - suffix;
        // A pure diff is ambiguous next to identical characters (typing
        // Enter before an existing newline), recording the edit one
        // character too late. Edits place the caret at their end, so
        // derive the start from it when that reproduces the text.
        let ins_chars: Vec<char> = insert.chars().collect();
        let mut start = prefix;
        let caret = doc.cursor_char.min(new.len());
        if caret >= ins_chars.len() {
            let from_caret = caret - ins_chars.len();
            let mut ok = from_caret <= old.len()
                && from_caret + delete_chars <= old.len()
                && new.len() == old.len() - delete_chars + ins_chars.len();
            if ok {
                for (i, c) in new.iter().enumerate() {
                    let expect = if i < from_caret {
                        old[i]
                    } else if i < from_caret + ins_chars.len() {
                        ins_chars[i - from_caret]
                    } else {
                        old[i - ins_chars.len() + delete_chars]
                    };
                    if *c != expect {
                        ok = false;
                        break;
                    }
                }
            }
            if ok {
                start = from_caret;
            }
        }
        m.ops.push(MacroOp {
            start_char: start as i64 - m.baseline_caret as i64,
            delete_chars,
            insert,
        });
        m.baseline_text = doc.text.clone();
    }

    pub fn play_macro(&mut self, now: f64) {
        if self.macro_state.recording {
            self.macro_state.recording = false;
        }
        if self.macro_state.ops.is_empty() {
            self.toast(t(self.lang(), "没有可播放的宏", "No macro to play"), now);
            return;
        }
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        let mut chars: Vec<char> = doc.text.chars().collect();
        let caret0 = doc.cursor_char.min(chars.len());
        let mut caret = caret0;
        let mut applied = 0usize;
        for op in &self.macro_state.ops {
            let start = (caret0 as i64 + op.start_char).max(0) as usize;
            let start = start.min(chars.len());
            let end = (start + op.delete_chars).min(chars.len());
            let ins: Vec<char> = op.insert.chars().collect();
            let ins_len = ins.len();
            chars.splice(start..end, ins);
            caret = start + ins_len;
            applied += 1;
        }
        let new_text: String = chars.into_iter().collect();
        if doc.replace_text(new_text, caret, None) {
            self.toast(format!("{} {}", t(self.lang(), "已播放宏，共", "Macro played:"), applied), now);
        } else {
            let _ = applied;
        }
    }

    pub fn save_macro(&mut self, now: f64) {
        let lang = self.lang();
        if self.macro_state.ops.is_empty() {
            self.toast(t(lang, "没有可保存的宏", "No macro to save"), now);
            return;
        }
        let Some(path) = self
            .file_dialog()
            .set_file_name("macro.dcmacro")
            .add_filter(t(lang, "Dc-Notepad 宏", "Dc-Notepad macro"), &["dcmacro", "json"])
            .save_file()
        else {
            return;
        };
        let mut out = String::from("{\n  \"ops\": [\n");
        for (i, op) in self.macro_state.ops.iter().enumerate() {
            let ins = json_escape(&op.insert);
            out.push_str(&format!(
                "    {{\"start\": {}, \"delete\": {}, \"insert\": \"{}\"}}{}\n",
                op.start_char,
                op.delete_chars,
                ins,
                if i + 1 < self.macro_state.ops.len() { "," } else { "" }
            ));
        }
        out.push_str("  ]\n}\n");
        match fs::write(&path, out) {
            Ok(_) => self.toast(format!("{} {}", t(lang, "宏已保存", "Macro saved"), path.display()), now),
            Err(e) => self.toast(format!("{}: {}", t(lang, "保存失败", "Save failed"), e), now),
        }
    }

    pub fn print_active(&mut self, now: f64) {
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        let text = doc.text.replace('\n', "\r\n");
        let tmp = std::env::temp_dir().join("dc_notepad_print.txt");
        if let Err(e) = fs::write(&tmp, text.as_bytes()) {
            self.toast(format!("{}: {}", t(self.lang(), "打印失败", "Print failed"), e), now);
            return;
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            let path = tmp.to_string_lossy().replace('\'', "''");
            let script = format!("Get-Content -LiteralPath '{}' -Encoding UTF8 | Out-Printer", path);
            match std::process::Command::new("powershell")
                .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &script])
                .creation_flags(0x0800_0000)
                .spawn()
            {
                Ok(_) => self.toast(t(self.lang(), "已发送到默认打印机", "Sent to default printer"), now),
                Err(e) => self.toast(format!("{}: {}", t(self.lang(), "打印失败", "Print failed"), e), now),
            }
        }
        #[cfg(not(windows))]
        {
            let _ = tmp;
            self.toast(
                t(self.lang(), "当前平台不支持直接打印", "Direct printing is not supported on this platform"),
                now,
            );
        }
    }

    fn transform_selection(&mut self, mut f: impl FnMut(&str) -> String) {
        let Some(doc) = self.docs.get_mut(self.active) else {
            return;
        };
        if doc.read_only {
            return;
        }
        let (a, b) = doc.selected_char_range();
        let (a, b) = (a.min(b), a.max(b));
        let whole = a == b;
        let chars: Vec<char> = doc.text.chars().collect();
        let (start, end) = if whole {
            (0, chars.len())
        } else {
            (a.min(chars.len()), b.min(chars.len()))
        };
        let sel: String = chars[start..end].iter().collect();
        let out = f(&sel);
        let mut new_chars: Vec<char> = Vec::with_capacity(chars.len() + out.len());
        new_chars.extend_from_slice(&chars[..start]);
        new_chars.extend(out.chars());
        let out_end = new_chars.len();
        new_chars.extend_from_slice(&chars[end..]);
        let new_text: String = new_chars.into_iter().collect();
        let (p, s) = if whole { (out_end, out_end) } else { (out_end, start) };
        doc.replace_text(new_text, p, Some(s));
    }

    fn check_monitored_files(&mut self, now: f64) {
        if now - self.last_monitor_check < 1.0 {
            return;
        }
        self.last_monitor_check = now;
        let mut reloaded: Vec<usize> = Vec::new();
        let mut conflicts = 0usize;
        for (i, doc) in self.docs.iter_mut().enumerate() {
            let Some(path) = doc.path.clone() else { continue };
            if doc.modified || doc.read_only {
                // Keep the disk mtime moving so the conflict is reported once,
                // without discarding the local unsaved edits.
                if let Some(mt) = file_mtime(&path) {
                    if doc.disk_mtime != Some(mt) {
                        doc.disk_mtime = Some(mt);
                        conflicts += 1;
                    }
                }
                continue;
            }
            let Some(mt) = file_mtime(&path) else { continue };
            if doc.disk_mtime == Some(mt) {
                continue;
            }
            let Ok(bytes) = fs::read(&path) else { continue };
            let (raw, enc) = TextEncoding::decode(&bytes);
            let eol = encoding::detect_line_ending(&raw).unwrap_or_else(LineEnding::default_for_os);
            let text = encoding::normalize_newlines(&raw);
            doc.load_disk_text(text, enc, eol);
            doc.disk_mtime = Some(mt);
            reloaded.push(i);
        }
        if !reloaded.is_empty() {
            if reloaded.contains(&self.active) {
                self.current_match = None;
                self.function_cache = None;
            }
            self.toast(
                t(self.lang(), "监控到文件变化，已重新载入", "File changed on disk, reloaded"),
                now,
            );
        }
        if conflicts > 0 && reloaded.is_empty() {
            self.toast(
                t(
                    self.lang(),
                    "文件已在外部修改（本地有未保存更改，未重新载入）",
                    "File changed on disk (unsaved edits kept, not reloaded)",
                ),
                now,
            );
        }
    }

    pub fn is_modal_open(&self) -> bool {
        self.pending_close.is_some()
            || self.show_prefs
            || self.show_about
            || self.show_goto
            || self.show_run
            || self.show_word_count
            || self.fif.open
    }

    fn handle_shortcuts(&mut self, ctx: &Context, now: f64) {
        let cmd = Modifiers::COMMAND;
        let shift = Modifiers::SHIFT;
        let alt = Modifiers::ALT;
        let mut fired: Vec<Action> = Vec::new();
        let mut check = |mods: Modifiers, key: Key, action: Action| {
            if ctx.input_mut(|i| i.consume_shortcut(&KeyboardShortcut::new(mods, key))) {
                fired.push(action);
            }
        };
        // More specific modifier combos first.
        check(cmd | shift, Key::S, Action::SaveAs);
        check(cmd | alt, Key::S, Action::SaveAll);
        check(cmd | shift, Key::W, Action::CloseAll);
        check(cmd | shift, Key::F, Action::FindInFiles);
        check(cmd | shift, Key::P, Action::PlayMacro);
        check(cmd | shift, Key::R, Action::ToggleMacroRecord);
        check(cmd | shift, Key::U, Action::Upper);
        check(cmd | shift, Key::Q, Action::ToggleBlockComment);
        check(cmd | shift, Key::Tab, Action::PrevTab);
        check(cmd | shift, Key::Z, Action::Redo);
        check(cmd | alt, Key::D, Action::InsertDateTime);
        check(shift, Key::F3, Action::FindPrev);
        check(shift, Key::F2, Action::PrevBookmark);
        check(cmd | shift, Key::O, Action::OpenFolder);
        check(cmd, Key::N, Action::New);
        check(cmd, Key::O, Action::Open);
        check(cmd, Key::S, Action::Save);
        check(cmd, Key::W, Action::Close);
        check(cmd, Key::F, Action::Find);
        check(cmd, Key::H, Action::Replace);
        check(cmd, Key::G, Action::GotoLine);
        check(cmd, Key::Z, Action::Undo);
        check(cmd, Key::Y, Action::Redo);
        check(cmd, Key::D, Action::DuplicateLine);
        check(cmd, Key::L, Action::DeleteLine);
        check(cmd, Key::Q, Action::ToggleComment);
        check(cmd, Key::J, Action::JoinLines);
        check(cmd, Key::P, Action::Print);
        check(cmd, Key::B, Action::GotoMatchingBrace);
        check(cmd, Key::U, Action::Lower);
        check(cmd, Key::F2, Action::ToggleBookmark);
        check(cmd, Key::Tab, Action::NextTab);
        check(cmd, Key::Plus, Action::ZoomIn);
        check(cmd, Key::Equals, Action::ZoomIn);
        check(cmd, Key::Minus, Action::ZoomOut);
        check(cmd, Key::Num0, Action::ZoomReset);
        check(Modifiers::NONE, Key::F3, Action::FindNext);
        check(Modifiers::NONE, Key::F2, Action::NextBookmark);
        check(Modifiers::NONE, Key::F5, Action::Run);
        check(Modifiers::NONE, Key::F11, Action::ToggleFullscreen);
        check(alt, Key::ArrowUp, Action::MoveLineUp);
        check(alt, Key::ArrowDown, Action::MoveLineDown);
        for action in fired {
            self.handle_action(ctx, now, action);
        }
        // Escape closes the find bar if no modal is open.
        if ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape)) && self.find_panel.open {
            self.find_panel.open = false;
            self.current_match = None;
            self.invalidate_active_highlight();
        }
        // Ctrl + mouse wheel zoom.
        let wheel = ctx.input_mut(|i| {
            if i.modifiers.command && i.smooth_scroll_delta.y.abs() > 0.5 {
                let d = i.smooth_scroll_delta.y;
                i.smooth_scroll_delta = egui::Vec2::ZERO;
                Some(d)
            } else {
                None
            }
        });
        if let Some(d) = wheel {
            if d > 0.0 {
                self.zoom_by(1.0, now);
            } else {
                self.zoom_by(-1.0, now);
            }
        }
    }

    fn handle_dropped_files(&mut self, ctx: &Context) {
        let files: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .filter_map(|f| f.path.clone())
                .collect()
        });
        for path in files {
            if path.is_file() {
                self.open_path(path, None);
            }
        }
    }

    pub fn now_datetime_string() -> String {
        // Notepad++ inserts local wall-clock time; the raw epoch clock is
        // UTC, so ask the OS for the local time first.
        #[cfg(target_os = "windows")]
        {
            #[repr(C)]
            struct SysTime {
                year: u16,
                month: u16,
                day_of_week: u16,
                day: u16,
                hour: u16,
                minute: u16,
                second: u16,
                milliseconds: u16,
            }
            extern "system" {
                fn GetLocalTime(st: *mut SysTime);
            }
            let mut st = SysTime {
                year: 0,
                month: 0,
                day_of_week: 0,
                day: 0,
                hour: 0,
                minute: 0,
                second: 0,
                milliseconds: 0,
            };
            unsafe { GetLocalTime(&mut st) };
            if st.year != 0 {
                return format!(
                    "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
                    st.year, st.month, st.day, st.hour, st.minute, st.second
                );
            }
        }
        use std::time::{SystemTime, UNIX_EPOCH};
        let secs = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let days = secs.div_euclid(86_400);
        let rem = secs.rem_euclid(86_400);
        let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
        // Convert days since 1970-01-01 to civil date (Howard Hinnant's algorithm).
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z - era * 146_097;
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let y = yoe + era * 400;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let d = doy - (153 * mp + 2) / 5 + 1;
        let mth = if mp < 10 { mp + 3 } else { mp - 9 };
        let y = if mth <= 2 { y + 1 } else { y };
        format!("{:04}-{:02}-{:02} {:02}:{:02}:{:02}", y, mth, d, h, m, s)
    }
}

impl eframe::App for DcNotepad {
    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        if self.parent_window.is_none() {
            use raw_window_handle::{HasDisplayHandle, HasWindowHandle};
            if let (Ok(w), Ok(d)) = (frame.window_handle(), frame.display_handle()) {
                self.parent_window = Some(ParentWindow { window: w.as_raw(), display: d.as_raw() });
            }
        }
        let now = ctx.input(|i| i.time);
        self.last_clock = now;
        self.ensure_style(ctx);
        let lang_now = self.lang();
        let desired_title = match self.docs.get(self.active) {
            Some(d) => format!("{} - {}", self.display_title(d, lang_now), APP_NAME),
            None => APP_NAME.to_string(),
        };
        if desired_title != self.window_title {
            self.window_title = desired_title.clone();
            ctx.send_viewport_cmd(ViewportCommand::Title(desired_title));
        }
        self.handle_close_request(ctx);
        self.update_macro_recording();
        for d in &mut self.docs {
            d.sync_burst(now);
        }
        if !self.is_modal_open() {
            self.handle_shortcuts(ctx, now);
        }
        self.handle_dropped_files(ctx);
        if self.settings.monitoring {
            self.check_monitored_files(now);
        }

        self.show_menu_bar(ctx);
        if self.settings.show_toolbar {
            self.show_toolbar(ctx);
        }
        self.show_tabs(ctx);
        if self.settings.show_status_bar {
            self.show_status_bar(ctx);
        }
        self.show_find_panel(ctx);
        self.show_fif_results(ctx);
        if self.run_open {
            self.show_run_console(ctx);
        }
        self.show_sidebar(ctx);
        if self.docs.is_empty() == false {
            egui::TopBottomPanel::top("dc_editor_top_border")
                .exact_height(4.0)
                .frame(egui::Frame::NONE.fill(ThemeSpec::c(self.theme.editor_bg)))
                .show(ctx, |ui| {
                    let r = ui.max_rect();
                    let lines = if self.theme.id == "classic" {
                        [0xE3E3E3u32, 0xA0A0A0, 0x696969]
                    } else {
                        [self.theme.border, self.theme.border, self.theme.border]
                    };
                    for (i, col) in lines.iter().enumerate() {
                        let y = r.top() + 1.5 + i as f32;
                        ui.painter().hline(
                            r.x_range(),
                            y,
                            egui::Stroke::new(1.0_f32, ThemeSpec::c(*col)),
                        );
                    }
                });
        }
        if self.settings.doc_map && !self.docs.is_empty() {
            self.show_docmap(ctx);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(ThemeSpec::c(self.theme.editor_bg)))
            .show(ctx, |ui| {
                self.show_editor_panel(ctx, ui, now);
            });
        self.show_dialogs(ctx, now);
        self.update_macro_recording();
        self.first_frame = false;
    }
}

impl DcNotepad {
    pub fn handle_action(&mut self, ctx: &Context, now: f64, action: Action) {
        match action {
            Action::New => self.new_document(),
            Action::Open => self.open_dialog(now),
            Action::OpenFolder => self.open_folder_dialog(),
            Action::OpenRecent(path) => self.open_path(path, None),
            Action::Save => {
                self.save_doc(self.active, false, now);
            }
            Action::SaveAs => {
                self.save_doc(self.active, true, now);
            }
            Action::SaveAll => {
                if self.save_all(now) {
                    self.toast(t(self.lang(), "已保存全部文件", "All files saved"), now);
                }
            }
            Action::Close => self.request_close(self.active, now),
            Action::CloseAll => self.request_close_all(now),
            Action::CloseOthers => {
                let active_id = self.active_id();
                let mut skipped = 0usize;
                for idx in (0..self.docs.len()).rev() {
                    if self.docs[idx].id != active_id {
                        if self.docs[idx].modified {
                            skipped += 1;
                        } else {
                            self.close_doc_by_index(idx);
                        }
                    }
                }
                if skipped > 0 {
                    self.toast(
                        format!(
                            "{} {} {}",
                            skipped,
                            t(self.lang(), "个未保存的文档已保留", "unsaved documents kept"),
                            ""
                        ),
                        now,
                    );
                }
            }
            Action::Print => self.print_active(now),
            Action::ReloadFromDisk => self.reload_active_from_disk(now),
            Action::Exit => {
                let dirty = self.docs.iter().any(|d| d.modified);
                if dirty {
                    self.pending_close = Some(PendingClose {
                        doc_id: u64::MAX,
                        exit: true,
                    });
                } else {
                    self.save_session_state();
                    self.allow_exit = true;
                    ctx.send_viewport_cmd(ViewportCommand::Close);
                }
            }
            Action::Undo => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if doc.undo() {
                        self.current_match = None;
                    }
                }
            }
            Action::Redo => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if doc.redo() {
                        self.current_match = None;
                    }
                }
            }
            Action::Copy => {
                if let Some(doc) = self.docs.get(self.active) {
                    let sel = doc.selected_text().to_string();
                    if !sel.is_empty() {
                        ctx.copy_text(sel);
                    }
                }
            }
            Action::Cut => {
                let sel = self
                    .docs
                    .get(self.active)
                    .map(|d| d.selected_text().to_string())
                    .unwrap_or_default();
                if !sel.is_empty() {
                    ctx.copy_text(sel);
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        doc.insert_text("");
                    }
                }
            }
            Action::Paste => {
                let text = arboard::Clipboard::new()
                    .ok()
                    .and_then(|mut c| c.get_text().ok());
                if let Some(text) = text {
                    let normalized = encoding::normalize_newlines(&text);
                    if let Some(doc) = self.docs.get_mut(self.active) {
                        doc.insert_text(&normalized);
                    }
                }
            }
            Action::SelectAll => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    let len = doc.char_len();
                    doc.pending_selection = Some((len, 0));
                    doc.cursor_char = len;
                    doc.sel_anchor = 0;
                    doc.update_cursor_metrics();
                }
            }
            Action::DuplicateLine => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.duplicate_line();
                }
            }
            Action::DeleteLine => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.delete_line();
                }
            }
            Action::MoveLineUp => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.move_line(true);
                }
            }
            Action::MoveLineDown => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.move_line(false);
                }
            }
            Action::ToggleComment => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if !doc.toggle_comment() {
                        self.toast(
                            t(self.lang(), "当前语言不支持行注释", "Line comment is not available for this syntax"),
                            now,
                        );
                    }
                }
            }
            Action::TrimTrailing => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if doc.trim_trailing_whitespace() {
                        self.toast(t(self.lang(), "已清除行尾空白", "Trailing whitespace removed"), now);
                    }
                }
            }
            Action::TrimLeading | Action::TrimBoth => {
                let both = matches!(action, Action::TrimBoth);
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if doc.trim_leading_whitespace(both) {
                        self.toast(t(self.lang(), "已清除行首空白", "Leading whitespace removed"), now);
                    }
                }
            }
            Action::SortLines | Action::SortLinesDesc => {
                let desc = matches!(action, Action::SortLinesDesc);
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.sort_lines_order(desc);
                }
            }
            Action::RemoveDuplicateLines | Action::RemoveConsecutiveDuplicates => {
                let consecutive = matches!(action, Action::RemoveConsecutiveDuplicates);
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.remove_duplicate_lines(consecutive);
                }
            }
            Action::RemoveEmptyLines(blank_chars) => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.remove_empty_lines(blank_chars);
                }
            }
            Action::JoinLines => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.join_lines();
                }
            }
            Action::ReverseLines => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.reverse_lines();
                }
            }
            Action::ConvertIndent(to_spaces) => {
                let tab = self.settings.tab_size;
                let ok = self
                    .docs
                    .get_mut(self.active)
                    .map(|d| d.convert_indent(to_spaces, tab))
                    .unwrap_or(false);
                if ok {
                    self.toast(t(self.lang(), "缩进已转换", "Indentation converted"), now);
                }
            }
            Action::ToggleBlockComment => self.toggle_block_comment(now),
            Action::CaseMode(mode) => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.convert_case_mode(mode);
                }
            }
            Action::Upper | Action::Lower => {
                let upper = matches!(action, Action::Upper);
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.convert_case(upper);
                }
            }
            Action::InsertDateTime => {
                let stamp = Self::now_datetime_string();
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.insert_text(&stamp);
                }
            }
            Action::Find => self.open_find_panel(false),
            Action::Replace => self.open_find_panel(true),
            Action::FindNext => self.search_next(true, now),
            Action::FindPrev => self.search_next(false, now),
            Action::GotoMatchingBrace => self.goto_matching_brace(now),
            Action::CountMatches => self.count_matches(now),
            Action::CloseSaved => {
                let mut closed = 0usize;
                for idx in (0..self.docs.len()).rev() {
                    if !self.docs[idx].modified {
                        self.close_doc_by_index(idx);
                        closed += 1;
                    }
                }
                if closed > 0 {
                    self.toast(
                        format!("{} {}", closed, t(self.lang(), "个已保存文档已关闭", "saved documents closed")),
                        now,
                    );
                }
            }
            Action::SaveTab(idx) => {
                self.save_doc(idx, false, now);
            }
            Action::CopyFullPath(idx) => {
                if let Some(path) = self.docs.get(idx).and_then(|d| d.path.clone()) {
                    let s = path.display().to_string();
                    ctx.copy_text(s.clone());
                    self.toast(
                        format!("{}: {}", t(self.lang(), "已复制路径", "Path copied"), s),
                        now,
                    );
                } else {
                    self.toast(
                        t(self.lang(), "当前文档尚未保存到磁盘", "Document has not been saved yet"),
                        now,
                    );
                }
            }
            Action::OpenContainingFolder(idx) => {
                if let Some(dir) = self
                    .docs
                    .get(idx)
                    .and_then(|d| d.path.as_ref())
                    .and_then(|p| p.parent())
                {
                    open_in_file_manager(dir);
                }
            }
            Action::GotoLine => {
                self.goto_input = self
                    .active_doc()
                    .map(|d| d.cursor_line.to_string())
                    .unwrap_or_default();
                self.show_goto = true;
                self.goto_focus = true;
            }
            Action::FindInFiles => {
                if self.fif.directory.trim().is_empty() {
                    if let Some(dir) = self
                        .active_doc()
                        .and_then(|d| d.path.as_ref())
                        .and_then(|p| p.parent())
                    {
                        self.fif.directory = dir.display().to_string();
                    } else if let Some(dir) = &self.settings.last_dir {
                        self.fif.directory = dir.clone();
                    }
                }
                if self.fif.needle.is_empty() && !self.find_panel.find.is_empty() {
                    self.fif.needle = self.find_panel.find.clone();
                }
                self.fif.open = true;
            }
            Action::ToggleBookmark => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    let line = doc.cursor_line.saturating_sub(1);
                    if !doc.bookmarks.remove(&line) {
                        doc.bookmarks.insert(line);
                    }
                }
            }
            Action::NextBookmark | Action::PrevBookmark => {
                let forward = matches!(action, Action::NextBookmark);
                let Some(doc) = self.docs.get(self.active) else {
                    return;
                };
                let cur = doc.cursor_line.saturating_sub(1);
                let target = if forward {
                    doc.bookmarks.range(cur + 1..).next().copied().or_else(|| doc.bookmarks.iter().next().copied())
                } else {
                    doc.bookmarks.range(..cur).next_back().copied().or_else(|| doc.bookmarks.iter().next_back().copied())
                };
                if let Some(line) = target {
                    self.goto_line_in_doc(line + 1);
                } else {
                    self.toast(t(self.lang(), "没有书签", "No bookmarks"), now);
                }
            }
            Action::SetSidebar(mode) => {
                if self.sidebar.mode == Some(mode) {
                    self.sidebar.mode = None;
                } else {
                    self.sidebar.mode = Some(mode);
                    self.sidebar.last_mode = mode;
                }
            }
            Action::ToggleSidebar => {
                if self.sidebar.mode.is_some() {
                    self.sidebar.mode = None;
                } else {
                    self.sidebar.mode = Some(self.sidebar.last_mode);
                }
            }
            Action::ToggleWrap => {
                self.settings.word_wrap = !self.settings.word_wrap;
                self.invalidate_active_highlight();
                self.save_settings();
            }
            Action::ToggleAllChars => {
                self.settings.show_all_chars = !self.settings.show_all_chars;
                self.save_settings();
            }
            Action::ToggleIndentGuide => {
                self.settings.indent_guide = !self.settings.indent_guide;
                self.save_settings();
            }
            Action::ToggleDocMap => {
                self.settings.doc_map = !self.settings.doc_map;
                self.save_settings();
            }
            Action::ToggleMonitoring => {
                self.settings.monitoring = !self.settings.monitoring;
                self.last_monitor_check = 0.0;
                self.save_settings();
                let msg = if self.settings.monitoring {
                    t(self.lang(), "已开启文件监控 (tail -f)", "File monitoring on (tail -f)")
                } else {
                    t(self.lang(), "已关闭文件监控", "File monitoring off")
                };
                self.toast(msg, now);
            }
            Action::ToggleSyncV => {
                self.settings.sync_v = !self.settings.sync_v;
                self.save_settings();
            }
            Action::ToggleSyncH => {
                self.settings.sync_h = !self.settings.sync_h;
                self.save_settings();
            }
            Action::PluginBase64(encode) => {
                let lang = self.lang();
                if encode {
                    let mut ok = false;
                    self.transform_selection(|s| { ok = true; base64_encode(s.as_bytes()) });
                    if ok { self.toast(t(lang, "Base64 编码完成", "Base64 encoded"), now); }
                } else {
                    let mut res: Option<String> = None;
                    self.transform_selection(|s| {
                        res = base64_decode(s);
                        res.clone().unwrap_or_else(|| s.to_string())
                    });
                    if res.is_none() {
                        self.toast(t(lang, "Base64 解码失败：内容无效", "Base64 decode failed: invalid input"), now);
                    } else {
                        self.toast(t(lang, "Base64 解码完成", "Base64 decoded"), now);
                    }
                }
            }
            Action::PluginUrl(encode) => {
                let lang = self.lang();
                if encode {
                    self.transform_selection(|s| url_encode(s));
                    self.toast(t(lang, "URL 编码完成", "URL encoded"), now);
                } else {
                    self.transform_selection(|s| url_decode(s));
                    self.toast(t(lang, "URL 解码完成", "URL decoded"), now);
                }
            }
            Action::ToggleBracketMatch => {
                self.settings.bracket_match = !self.settings.bracket_match;
                self.invalidate_active_highlight();
                self.save_settings();
            }
            Action::ToggleToolbar => {
                self.settings.show_toolbar = !self.settings.show_toolbar;
                self.save_settings();
            }
            Action::ToggleStatusBar => {
                self.settings.show_status_bar = !self.settings.show_status_bar;
                self.save_settings();
            }
            Action::ZoomIn => self.zoom_by(1.0, now),
            Action::ZoomOut => self.zoom_by(-1.0, now),
            Action::ZoomReset => {
                self.settings.editor_font_size = 15.0;
                self.invalidate_all_highlight();
                self.save_settings();
            }
            Action::ToggleFullscreen => {
                self.fullscreen = !self.fullscreen;
                ctx.send_viewport_cmd(ViewportCommand::Fullscreen(self.fullscreen));
            }
            Action::ToggleAlwaysOnTop => {
                self.settings.always_on_top = !self.settings.always_on_top;
                self.save_settings();
                self.style_theme = None;
            }
            Action::SetTheme(id) => self.set_theme(id),
            Action::SetEncoding(enc) => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if doc.set_encoding(enc) {
                        self.toast(
                            format!("{}: {}", t(self.lang(), "编码已改为", "Encoding changed to"), enc.short()),
                            now,
                        );
                    }
                }
            }
            Action::SetEol(eol) => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    if doc.set_eol(eol) {
                        self.toast(
                            format!("{}: {}", t(self.lang(), "换行符已改为", "Line ending changed to"), eol.short()),
                            now,
                        );
                    }
                }
            }
            Action::SetSyntax(name) => {
                if let Some(doc) = self.docs.get_mut(self.active) {
                    doc.syntax = self.syntax.normalize_name(&name);
                    doc.invalidate_highlight();
                    self.function_cache = None;
                }
            }
            Action::ToggleLanguage => {
                let next = self.lang().toggle();
                self.set_language(next);
            }
            Action::SetLang(lang) => self.set_language(lang),
            Action::ShowAbout => self.show_about = true,
            Action::ShowPrefs => {
                self.show_prefs = true;
                self.prefs_lang = None;
                self.prefs_theme = None;
            }
            Action::Run => {
                self.show_run = true;
                self.run_focus = true;
            }
            Action::WordCount => self.show_word_count = true,
            Action::ToggleMacroRecord => self.toggle_macro_record(now),
            Action::PlayMacro => self.play_macro(now),
            Action::SaveMacro => self.save_macro(now),
            Action::ClearMacro => {
                self.macro_state.ops.clear();
                self.toast(t(self.lang(), "宏已清空", "Macro cleared"), now);
            }
            Action::SwitchTo(idx) => self.switch_to(idx),
            Action::NextTab => {
                if !self.docs.is_empty() {
                    self.switch_to((self.active + 1) % self.docs.len());
                }
            }
            Action::PrevTab => {
                if !self.docs.is_empty() {
                    self.switch_to((self.active + self.docs.len() - 1) % self.docs.len());
                }
            }
        }
    }
}

const MENU_ROW_HEIGHT: f32 = 24.0;
const MENU_TEXT_LEFT: f32 = 22.0;
const MENU_RIGHT_PAD: f32 = 10.0;
const SUBMENU_PAD: &str = "     ";

#[derive(Clone, Copy, PartialEq, Eq)]
enum MenuMark {
    None,
    Check,
    Radio,
}

fn mitem(ui: &mut egui::Ui, label: &str, shortcut: &str) -> bool {
    menu_row(ui, label, shortcut, MenuMark::None, true)
}

fn mcheck(ui: &mut egui::Ui, label: &str, checked: bool) -> bool {
    let mark = if checked { MenuMark::Check } else { MenuMark::None };
    menu_row(ui, label, "", mark, true)
}

fn mradio(ui: &mut egui::Ui, label: &str, checked: bool) -> bool {
    let mark = if checked { MenuMark::Radio } else { MenuMark::None };
    menu_row(ui, label, "", mark, true)
}

fn mdim(ui: &mut egui::Ui, label: &str) {
    menu_row(ui, label, "", MenuMark::None, false);
}

fn msub<R>(
    ui: &mut egui::Ui,
    label: impl Into<String>,
    add_contents: impl FnOnce(&mut egui::Ui) -> R,
) -> egui::InnerResponse<Option<R>> {
    ui.menu_button(format!("{}{}", SUBMENU_PAD, label.into()), add_contents)
}

fn menu_row(
    ui: &mut egui::Ui,
    label: &str,
    shortcut: &str,
    mark: MenuMark,
    enabled: bool,
) -> bool {
    let height = ui.spacing().interact_size.y.max(MENU_ROW_HEIGHT);
    let text_color = if enabled {
        ui.visuals().text_color()
    } else {
        ui.visuals().weak_text_color()
    };
    let (galley, shortcut_galley) = {
        let font_id = egui::TextStyle::Button.resolve(ui.style());
        let painter = ui.painter();
        let galley = painter.layout_no_wrap(label.to_owned(), font_id.clone(), text_color);
        let shortcut_galley = if shortcut.is_empty() {
            None
        } else {
            Some(painter.layout_no_wrap(shortcut.to_owned(), font_id, text_color))
        };
        (galley, shortcut_galley)
    };
    let shortcut_gap = 12.0;
    let intrinsic = MENU_TEXT_LEFT
        + galley.size().x
        + MENU_RIGHT_PAD
        + shortcut_galley
            .as_ref()
            .map(|g| g.size().x + shortcut_gap)
            .unwrap_or(0.0);
    let width = ui.min_rect().width().max(intrinsic);
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(egui::vec2(width, height), sense);
    let hovered = enabled && response.hovered();
    let highlight = ui.visuals().widgets.hovered.weak_bg_fill;
    let painter = ui.painter();
    if hovered {
        painter.rect_filled(rect, egui::CornerRadius::ZERO, highlight);
    } else if mark != MenuMark::None {
        let gutter =
            egui::Rect::from_min_size(rect.min, egui::vec2(MENU_TEXT_LEFT, rect.height()));
        painter.rect_filled(gutter, egui::CornerRadius::ZERO, highlight);
    }
    if mark != MenuMark::None {
        let cx = rect.min.x + MENU_TEXT_LEFT * 0.5;
        let cy = rect.center().y;
        match mark {
            MenuMark::Check => {
                let stroke = egui::Stroke::new(1.6_f32, text_color);
                painter.line_segment(
                    [egui::pos2(cx - 4.5, cy), egui::pos2(cx - 1.5, cy + 3.0)],
                    stroke,
                );
                painter.line_segment(
                    [egui::pos2(cx - 1.5, cy + 3.0), egui::pos2(cx + 4.5, cy - 3.5)],
                    stroke,
                );
            }
            MenuMark::Radio => {
                painter.circle_filled(egui::pos2(cx, cy), 2.5, text_color);
            }
            MenuMark::None => {}
        }
    }
    let text_pos = egui::pos2(
        rect.min.x + MENU_TEXT_LEFT,
        rect.center().y - galley.size().y * 0.5,
    );
    painter.galley(text_pos, galley, text_color);
    if let Some(shortcut_galley) = shortcut_galley {
        let shortcut_pos = egui::pos2(
            rect.max.x - MENU_RIGHT_PAD - shortcut_galley.size().x,
            rect.center().y - shortcut_galley.size().y * 0.5,
        );
        painter.galley(shortcut_pos, shortcut_galley, text_color);
    }
    response.clicked()
}

/// Paint a status-bar segment like a flat clickable menu without a button frame.
fn open_in_file_manager(dir: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer").arg(dir).spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(dir).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
    }
}

/// Paint a status-bar segment like a flat clickable menu without a button frame.
fn status_flat<R>(ui: &mut egui::Ui, theme: &ThemeSpec, add: impl FnOnce(&mut egui::Ui) -> R) -> R {
    ui.scope(|ui| {
        let hover_bg = ThemeSpec::c(theme.hover_bg);
        let accent = ThemeSpec::c(theme.accent);
        let v = ui.visuals_mut();
        v.widgets.inactive.weak_bg_fill = egui::Color32::TRANSPARENT;
        v.widgets.inactive.bg_fill = egui::Color32::TRANSPARENT;
        v.widgets.inactive.bg_stroke = egui::Stroke::NONE;
        v.widgets.hovered.weak_bg_fill = hover_bg;
        v.widgets.hovered.bg_fill = hover_bg;
        v.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.4));
        v.widgets.active.weak_bg_fill = hover_bg;
        v.widgets.active.bg_fill = hover_bg;
        v.widgets.open.weak_bg_fill = hover_bg;
        v.widgets.open.bg_fill = hover_bg;
        v.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, accent.gamma_multiply(0.4));
        ui.spacing_mut().button_padding = egui::vec2(7.0, 2.0);
        add(ui)
    })
    .inner
}

impl DcNotepad {
    pub fn show_menu_bar(&mut self, ctx: &Context) {
        let lang = self.lang();
        let mut acts: Vec<Action> = Vec::new();
        let panel_bg = ThemeSpec::c(self.theme.menu_bg);
        egui::TopBottomPanel::top("dc_menu_bar")
            .frame(egui::Frame::NONE.fill(panel_bg).inner_margin(egui::Margin::symmetric(2, 1)))
            .show(ctx, |ui| {
                egui::menu::bar(ui, |ui| {
                    ui.style_mut().text_styles.insert(
                        egui::TextStyle::Button,
                        egui::FontId::new(
                            13.0,
                            egui::FontFamily::Name(crate::theme::FONT_FAMILY_MENU.into()),
                        ),
                    );
                    ui.spacing_mut().item_spacing.x = 6.0;
                    ui.spacing_mut().button_padding = egui::vec2(4.0, 2.0);
                    self.menu_file(ui, lang, &mut acts);
                    self.menu_edit(ui, lang, &mut acts);
                    self.menu_search(ui, lang, &mut acts);
                    self.menu_view(ui, lang, &mut acts);
                    self.menu_encoding(ui, lang, &mut acts);
                    self.menu_syntax(ui, lang, &mut acts);
                    self.menu_settings(ui, lang, &mut acts);
                    self.menu_tools(ui, lang, &mut acts);
                    self.menu_macro(ui, lang, &mut acts);
                    self.menu_run(ui, lang, &mut acts);
                    self.menu_plugin(ui, lang, &mut acts);
                    self.menu_window(ui, lang, &mut acts);
                    self.menu_help(ui, lang, &mut acts);
                });
            });
        let now = ctx.input(|i| i.time);
        let had_acts = !acts.is_empty();
        for a in acts {
            self.handle_action(ctx, now, a);
        }
        if had_acts {
            self.refocus_editor_after_command(ctx);
        }
    }

    fn refocus_editor_after_command(&self, ctx: &Context) {
        if self.is_modal_open() {
            return;
        }
        if let Some(doc) = self.docs.get(self.active) {
            ctx.memory_mut(|m| m.request_focus(egui::Id::new(("dc_editor", doc.id))));
        }
    }

    fn menu_file(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "文件(F)", "File"), |ui| {
            ui.set_min_width(260.0);
            if mitem(ui, t(lang, "新建", "New"), "Ctrl+N") { acts.push(Action::New); ui.close_menu(); }
            if mitem(ui, t(lang, "打开...", "Open..."), "Ctrl+O") { acts.push(Action::Open); ui.close_menu(); }
            if mitem(ui, t(lang, "打开文件夹为工作区...", "Open Folder as Workspace..."), "Ctrl+Shift+O") { acts.push(Action::OpenFolder); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "保存", "Save"), "Ctrl+S") { acts.push(Action::Save); ui.close_menu(); }
            if mitem(ui, t(lang, "另存为...", "Save As..."), "Ctrl+Shift+S") { acts.push(Action::SaveAs); ui.close_menu(); }
            if mitem(ui, t(lang, "全部保存", "Save All"), "Ctrl+Alt+S") { acts.push(Action::SaveAll); ui.close_menu(); }
            if mitem(ui, t(lang, "打印...", "Print..."), "Ctrl+P") { acts.push(Action::Print); ui.close_menu(); }
            if mitem(ui, t(lang, "从磁盘重新载入", "Reload from Disk"), "") { acts.push(Action::ReloadFromDisk); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "关闭", "Close"), "Ctrl+W") { acts.push(Action::Close); ui.close_menu(); }
            if mitem(ui, t(lang, "关闭全部", "Close All"), "Ctrl+Shift+W") { acts.push(Action::CloseAll); ui.close_menu(); }
            if mitem(ui, t(lang, "关闭其他", "Close Others"), "") { acts.push(Action::CloseOthers); ui.close_menu(); }
            if mitem(ui, t(lang, "关闭已保存的文档", "Close Saved Tabs"), "") { acts.push(Action::CloseSaved); ui.close_menu(); }
            ui.separator();
            msub(ui, t(lang, "最近打开的文件", "Recent Files"), |ui| {
                if self.settings.recent_files.is_empty() {
                    mdim(ui, t(lang, "（无）", "(empty)"));
                }
                for p in &self.settings.recent_files {
                    let name = Path::new(p).file_name().and_then(|n| n.to_str()).unwrap_or(p);
                    if mitem(ui, name, p) {
                        acts.push(Action::OpenRecent(PathBuf::from(p)));
                        ui.close_menu();
                    }
                }
            });
            ui.separator();
            if mitem(ui, t(lang, "退出", "Exit"), "Alt+F4") { acts.push(Action::Exit); ui.close_menu(); }
        });
    }

    fn menu_edit(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "编辑(E)", "Edit"), |ui| {
            ui.set_min_width(250.0);
            if mitem(ui, t(lang, "撤销", "Undo"), "Ctrl+Z") { acts.push(Action::Undo); ui.close_menu(); }
            if mitem(ui, t(lang, "重做", "Redo"), "Ctrl+Y") { acts.push(Action::Redo); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "剪切", "Cut"), "Ctrl+X") { acts.push(Action::Cut); ui.close_menu(); }
            if mitem(ui, t(lang, "复制", "Copy"), "Ctrl+C") { acts.push(Action::Copy); ui.close_menu(); }
            if mitem(ui, t(lang, "粘贴", "Paste"), "Ctrl+V") { acts.push(Action::Paste); ui.close_menu(); }
            if mitem(ui, t(lang, "全选", "Select All"), "Ctrl+A") { acts.push(Action::SelectAll); ui.close_menu(); }
            ui.separator();
            msub(ui, t(lang, "行操作", "Line Operations"), |ui| {
                ui.set_min_width(250.0);
                if mitem(ui, t(lang, "复制当前行", "Duplicate Line"), "Ctrl+D") { acts.push(Action::DuplicateLine); ui.close_menu(); }
                if mitem(ui, t(lang, "删除当前行", "Delete Line"), "Ctrl+L") { acts.push(Action::DeleteLine); ui.close_menu(); }
                if mitem(ui, t(lang, "上移当前行", "Move Line Up"), "Alt+Up") { acts.push(Action::MoveLineUp); ui.close_menu(); }
                if mitem(ui, t(lang, "下移当前行", "Move Line Down"), "Alt+Down") { acts.push(Action::MoveLineDown); ui.close_menu(); }
                if mitem(ui, t(lang, "合并行", "Join Lines"), "Ctrl+J") { acts.push(Action::JoinLines); ui.close_menu(); }
                ui.separator();
                if mitem(ui, t(lang, "按字典序升序排序", "Sort Lines Lexicographically Ascending"), "") { acts.push(Action::SortLines); ui.close_menu(); }
                if mitem(ui, t(lang, "按字典序降序排序", "Sort Lines Lexicographically Descending"), "") { acts.push(Action::SortLinesDesc); ui.close_menu(); }
                if mitem(ui, t(lang, "反转行顺序", "Reverse Line Order"), "") { acts.push(Action::ReverseLines); ui.close_menu(); }
                ui.separator();
                if mitem(ui, t(lang, "删除重复行", "Remove Duplicate Lines"), "") { acts.push(Action::RemoveDuplicateLines); ui.close_menu(); }
                if mitem(ui, t(lang, "删除连续重复行", "Remove Consecutive Duplicate Lines"), "") { acts.push(Action::RemoveConsecutiveDuplicates); ui.close_menu(); }
                if mitem(ui, t(lang, "删除空行", "Remove Empty Lines"), "") { acts.push(Action::RemoveEmptyLines(false)); ui.close_menu(); }
                if mitem(ui, t(lang, "删除仅含空白的行", "Remove Empty Lines (containing blank chars)"), "") { acts.push(Action::RemoveEmptyLines(true)); ui.close_menu(); }
                ui.separator();
                if mitem(ui, t(lang, "切换行注释", "Toggle Line Comment"), "Ctrl+Q") { acts.push(Action::ToggleComment); ui.close_menu(); }
                if mitem(ui, t(lang, "切换块注释", "Toggle Block Comment"), "Ctrl+Shift+Q") { acts.push(Action::ToggleBlockComment); ui.close_menu(); }
            });
            msub(ui, t(lang, "大小写转换", "Convert Case"), |ui| {
                if mitem(ui, t(lang, "转为大写", "UPPERCASE"), "Ctrl+Shift+U") { acts.push(Action::CaseMode(CaseMode::Upper)); ui.close_menu(); }
                if mitem(ui, t(lang, "转为小写", "lowercase"), "Ctrl+U") { acts.push(Action::CaseMode(CaseMode::Lower)); ui.close_menu(); }
                if mitem(ui, t(lang, "每个单词首字母大写", "Proper Case"), "") { acts.push(Action::CaseMode(CaseMode::Proper)); ui.close_menu(); }
                if mitem(ui, t(lang, "句首字母大写", "Sentence case"), "") { acts.push(Action::CaseMode(CaseMode::Sentence)); ui.close_menu(); }
                if mitem(ui, t(lang, "大小写反转", "Invert Case"), "") { acts.push(Action::CaseMode(CaseMode::Invert)); ui.close_menu(); }
                if mitem(ui, t(lang, "随机大小写", "Random Case"), "") { acts.push(Action::CaseMode(CaseMode::Random)); ui.close_menu(); }
            });
            msub(ui, t(lang, "空白字符操作", "Whitespace Operations"), |ui| {
                ui.set_min_width(250.0);
                if mitem(ui, t(lang, "制表符转空格", "TAB to Space"), "") { acts.push(Action::ConvertIndent(true)); ui.close_menu(); }
                if mitem(ui, t(lang, "空格转制表符", "Space to TAB"), "") { acts.push(Action::ConvertIndent(false)); ui.close_menu(); }
                ui.separator();
                if mitem(ui, t(lang, "清除行尾空白", "Trim Trailing Whitespace"), "") { acts.push(Action::TrimTrailing); ui.close_menu(); }
                if mitem(ui, t(lang, "清除行首空白", "Trim Leading Whitespace"), "") { acts.push(Action::TrimLeading); ui.close_menu(); }
                if mitem(ui, t(lang, "清除行首行尾空白", "Trim Leading and Trailing Whitespace"), "") { acts.push(Action::TrimBoth); ui.close_menu(); }
            });
            ui.separator();
            if mitem(ui, t(lang, "插入日期时间", "Insert Date/Time"), "Ctrl+Alt+D") { acts.push(Action::InsertDateTime); ui.close_menu(); }
        });
    }

    fn menu_search(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "搜索(S)", "Search"), |ui| {
            ui.set_min_width(250.0);
            if mitem(ui, t(lang, "查找...", "Find..."), "Ctrl+F") { acts.push(Action::Find); ui.close_menu(); }
            if mitem(ui, t(lang, "替换...", "Replace..."), "Ctrl+H") { acts.push(Action::Replace); ui.close_menu(); }
            if mitem(ui, t(lang, "查找下一个", "Find Next"), "F3") { acts.push(Action::FindNext); ui.close_menu(); }
            if mitem(ui, t(lang, "查找上一个", "Find Previous"), "Shift+F3") { acts.push(Action::FindPrev); ui.close_menu(); }
            if mitem(ui, t(lang, "统计匹配数", "Count Matches"), "") { acts.push(Action::CountMatches); ui.close_menu(); }
            if mitem(ui, t(lang, "在文件中查找...", "Find in Files..."), "Ctrl+Shift+F") { acts.push(Action::FindInFiles); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "转到行...", "Go to Line..."), "Ctrl+G") { acts.push(Action::GotoLine); ui.close_menu(); }
            if mitem(ui, t(lang, "转到匹配的括号", "Go to Matching Brace"), "Ctrl+B") { acts.push(Action::GotoMatchingBrace); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "切换书签", "Toggle Bookmark"), "Ctrl+F2") { acts.push(Action::ToggleBookmark); ui.close_menu(); }
            if mitem(ui, t(lang, "下一个书签", "Next Bookmark"), "F2") { acts.push(Action::NextBookmark); ui.close_menu(); }
            if mitem(ui, t(lang, "上一个书签", "Previous Bookmark"), "Shift+F2") { acts.push(Action::PrevBookmark); ui.close_menu(); }
        });
    }

    fn menu_view(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        let s = &self.settings;
        let sidebar = self.sidebar.mode;
        ui.menu_button(t(lang, "视图(V)", "View"), |ui| {
            ui.set_min_width(260.0);
            msub(ui, t(lang, "侧边栏", "Sidebar"), |ui| {
                if mradio(ui, t(lang, "文件夹工作区", "Folder as Workspace"), sidebar == Some(SidebarMode::Explorer)) {
                    acts.push(Action::SetSidebar(SidebarMode::Explorer)); ui.close_menu();
                }
                if mradio(ui, t(lang, "文档列表", "Document List"), sidebar == Some(SidebarMode::Documents)) {
                    acts.push(Action::SetSidebar(SidebarMode::Documents)); ui.close_menu();
                }
                if mradio(ui, t(lang, "函数列表", "Function List"), sidebar == Some(SidebarMode::Functions)) {
                    acts.push(Action::SetSidebar(SidebarMode::Functions)); ui.close_menu();
                }
                ui.separator();
                if mitem(ui, t(lang, "显示/隐藏侧边栏", "Show/Hide Sidebar"), "") {
                    acts.push(Action::ToggleSidebar); ui.close_menu();
                }
            });
            ui.separator();
            if mcheck(ui, t(lang, "自动换行", "Word Wrap"), s.word_wrap) { acts.push(Action::ToggleWrap); ui.close_menu(); }
            if mcheck(ui, t(lang, "显示所有字符", "Show All Characters"), s.show_all_chars) { acts.push(Action::ToggleAllChars); ui.close_menu(); }
            if mcheck(ui, t(lang, "缩进参考线", "Indent Guide"), s.indent_guide) { acts.push(Action::ToggleIndentGuide); ui.close_menu(); }
            if mcheck(ui, t(lang, "文档结构图", "Document Map"), s.doc_map) { acts.push(Action::ToggleDocMap); ui.close_menu(); }
            if mcheck(ui, t(lang, "同步垂直滚动", "Synchronize Vertical Scrolling"), s.sync_v) { acts.push(Action::ToggleSyncV); ui.close_menu(); }
            if mcheck(ui, t(lang, "同步水平滚动", "Synchronize Horizontal Scrolling"), s.sync_h) { acts.push(Action::ToggleSyncH); ui.close_menu(); }
            if mcheck(ui, t(lang, "监控文件变化 (tail -f)", "Monitoring (tail -f)"), s.monitoring) { acts.push(Action::ToggleMonitoring); ui.close_menu(); }
            if mcheck(ui, t(lang, "括号匹配高亮", "Brace Match Highlight"), s.bracket_match) { acts.push(Action::ToggleBracketMatch); ui.close_menu(); }
            if mcheck(ui, t(lang, "显示工具栏", "Show Toolbar"), s.show_toolbar) { acts.push(Action::ToggleToolbar); ui.close_menu(); }
            if mcheck(ui, t(lang, "显示状态栏", "Show Status Bar"), s.show_status_bar) { acts.push(Action::ToggleStatusBar); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "放大", "Zoom In"), "Ctrl++") { acts.push(Action::ZoomIn); ui.close_menu(); }
            if mitem(ui, t(lang, "缩小", "Zoom Out"), "Ctrl+-") { acts.push(Action::ZoomOut); ui.close_menu(); }
            if mitem(ui, t(lang, "重置缩放", "Restore Default Zoom"), "Ctrl+0") { acts.push(Action::ZoomReset); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "切换全屏", "Toggle Full Screen"), "F11") { acts.push(Action::ToggleFullscreen); ui.close_menu(); }
            if mcheck(ui, t(lang, "窗口置顶", "Always on Top"), s.always_on_top) { acts.push(Action::ToggleAlwaysOnTop); ui.close_menu(); }
        });
    }

    fn menu_encoding(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        let cur_enc = self.active_doc().map(|d| d.encoding);
        let cur_eol = self.active_doc().map(|d| d.eol);
        ui.menu_button(t(lang, "编码(N)", "Encoding"), |ui| {
            ui.set_min_width(270.0);
            for enc in TextEncoding::ALL {
                if mradio(ui, enc.menu_label(lang), cur_enc == Some(enc)) {
                    acts.push(Action::SetEncoding(enc)); ui.close_menu();
                }
            }
            ui.separator();
            msub(ui, t(lang, "转换换行符", "Convert to EOL"), |ui| {
                for eol in [LineEnding::Crlf, LineEnding::Lf, LineEnding::Cr] {
                    if mradio(ui, eol.label(lang), cur_eol == Some(eol)) {
                        acts.push(Action::SetEol(eol)); ui.close_menu();
                    }
                }
            });
        });
    }

    fn menu_syntax(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        let cur = self.active_doc().map(|d| d.syntax.clone()).unwrap_or_else(|| PLAIN_TEXT.to_string());
        ui.menu_button(t(lang, "语言(L)", "Language"), |ui| {
            ui.set_min_width(240.0);
            egui::ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                for name in &self.syntax.language_names {
                    let label = self.syntax.display_name(name, lang);
                    if mradio(ui, label, cur == *name) {
                        acts.push(Action::SetSyntax(name.clone())); ui.close_menu();
                    }
                }
            });
        });
    }

    fn menu_tools(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "工具(O)", "Tools"), |ui| {
            ui.set_min_width(250.0);
            if mitem(ui, t(lang, "运行命令...", "Run..."), "F5") { acts.push(Action::Run); ui.close_menu(); }
            if mitem(ui, t(lang, "字数统计...", "Word Count..."), "") { acts.push(Action::WordCount); ui.close_menu(); }
        });
    }

    fn menu_macro(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "宏(M)", "Macro"), |ui| {
            ui.set_min_width(240.0);
            let rec_label = if self.macro_state.recording {
                t(lang, "停止录制", "Stop Recording")
            } else {
                t(lang, "开始录制", "Start Recording")
            };
            if mitem(ui, rec_label, "Ctrl+Shift+R") { acts.push(Action::ToggleMacroRecord); ui.close_menu(); }
            if mitem(ui, t(lang, "播放宏", "Playback"), "Ctrl+Shift+P") { acts.push(Action::PlayMacro); ui.close_menu(); }
            ui.separator();
            if mitem(ui, t(lang, "保存宏...", "Save Macro..."), "") { acts.push(Action::SaveMacro); ui.close_menu(); }
            if mitem(ui, t(lang, "清空宏", "Clear Macro"), "") { acts.push(Action::ClearMacro); ui.close_menu(); }
        });
    }

    fn menu_run(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "运行(R)", "Run"), |ui| {
            ui.set_min_width(220.0);
            if mitem(ui, t(lang, "运行命令...", "Run..."), "F5") { acts.push(Action::Run); ui.close_menu(); }
        });
    }

    fn menu_plugin(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "插件(P)", "Plugins"), |ui| {
            ui.set_min_width(230.0);
            msub(ui, "MIME Tools", |ui| {
                ui.set_min_width(200.0);
                if mitem(ui, t(lang, "Base64 编码", "Base64 Encode"), "") { acts.push(Action::PluginBase64(true)); ui.close_menu(); }
                if mitem(ui, t(lang, "Base64 解码", "Base64 Decode"), "") { acts.push(Action::PluginBase64(false)); ui.close_menu(); }
                ui.separator();
                if mitem(ui, t(lang, "URL 编码", "URL Encode"), "") { acts.push(Action::PluginUrl(true)); ui.close_menu(); }
                if mitem(ui, t(lang, "URL 解码", "URL Decode"), "") { acts.push(Action::PluginUrl(false)); ui.close_menu(); }
            });
            ui.separator();
            mdim(ui, t(lang, "插件管理...", "Plugins Admin..."));
        });
    }

    fn menu_settings(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "设置(T)", "Settings"), |ui| {
            ui.set_min_width(240.0);
            if mitem(ui, t(lang, "首选项...", "Preferences..."), "") { acts.push(Action::ShowPrefs); ui.close_menu(); }
            ui.separator();
            msub(ui, t(lang, "主题配色", "Color Theme"), |ui| {
                for th in THEMES.iter() {
                    if mradio(ui, th.name(lang), self.theme.id == th.id) {
                        acts.push(Action::SetTheme(th.id)); ui.close_menu();
                    }
                }
            });
            msub(ui, t(lang, "界面语言", "UI Language"), |ui| {
                ui.set_min_width(180.0);
                if mradio(ui, "简体中文", lang == Lang::Zh) { acts.push(Action::SetLang(Lang::Zh)); ui.close_menu(); }
                if mradio(ui, "English", lang == Lang::En) { acts.push(Action::SetLang(Lang::En)); ui.close_menu(); }
            });
        });
    }

    fn menu_window(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button(t(lang, "窗口(W)", "Window"), |ui| {
            ui.set_min_width(250.0);
            if mitem(ui, t(lang, "下一个文档", "Next Document"), "Ctrl+Tab") { acts.push(Action::NextTab); ui.close_menu(); }
            if mitem(ui, t(lang, "上一个文档", "Previous Document"), "Ctrl+Shift+Tab") { acts.push(Action::PrevTab); ui.close_menu(); }
            ui.separator();
            for (idx, doc) in self.docs.iter().enumerate() {
                let label = format!("{}{}", self.display_title(doc, lang), if doc.modified { " *" } else { "" });
                if mradio(ui, &label, idx == self.active) {
                    acts.push(Action::SwitchTo(idx)); ui.close_menu();
                }
            }
        });
    }

    fn menu_help(&self, ui: &mut egui::Ui, lang: Lang, acts: &mut Vec<Action>) {
        ui.menu_button("?", |ui| {
            ui.set_min_width(280.0);
            if mitem(ui, &format!("{} {}", t(lang, "关于", "About"), APP_NAME), "") {
                acts.push(Action::ShowAbout);
                ui.close_menu();
            }
            ui.separator();
            ui.hyperlink_to(t(lang, "官方网站  http://d.5300.cn", "Official Website  http://d.5300.cn"), i18n::WEBSITE);
            ui.hyperlink_to("GitHub  dengcao/Dc-Notepad", i18n::GITHUB_URL);
            ui.hyperlink_to("Gitee  dengzhenhua/Dc-Notepad", i18n::GITEE_URL);
            ui.separator();
            ui.hyperlink_to(t(lang, "参考项目 Notepad++", "Reference project Notepad++"), i18n::NPP_URL);
            ui.label(
                RichText::new(format!("{} {}", t(lang, "作者：", "Author:"), lang.pick(i18n::AUTHOR_CN, i18n::AUTHOR_EN)))
                    .small()
                    .color(ThemeSpec::c(self.theme.muted)),
            );
        });
    }

    pub fn show_toolbar(&mut self, ctx: &Context) {
        let lang = self.lang();
        let theme = self.theme;
        let mut acts: Vec<Action> = Vec::new();
        let bg = ThemeSpec::c(theme.toolbar_bg);
        let sidebar = self.sidebar.mode;
        let wrap_on = self.settings.word_wrap;
        let all_chars = self.settings.show_all_chars;
        let indent_guide = self.settings.indent_guide;
        let doc_map = self.settings.doc_map;
        let monitoring = self.settings.monitoring;
        let sync_v = self.settings.sync_v;
        let sync_h = self.settings.sync_h;
        let recording = self.macro_state.recording;
        let has_macro = !self.macro_state.ops.is_empty();
        let tex = &self.icon_tex;
        egui::TopBottomPanel::top("dc_toolbar")
            .exact_height(25.0)
            .frame(
                egui::Frame::NONE
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(4, 0)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = egui::vec2(0.0, 0.0);
                    let btn = |ui: &mut egui::Ui,
                               icon: &str,
                               zh: &str,
                               en: &str,
                               active: bool,
                               enabled: bool|
                     -> bool {
                        icons::npp_icon_button(ui, tex, icon, t(lang, zh, en), active, enabled, &theme)
                    };
                    let sep = |ui: &mut egui::Ui| icons::npp_toolbar_separator(ui, &theme);
                    if btn(ui, "newfile", "新建 (Ctrl+N)", "New (Ctrl+N)", false, true) { acts.push(Action::New); }
                    if btn(ui, "openfile", "打开 (Ctrl+O)", "Open (Ctrl+O)", false, true) { acts.push(Action::Open); }
                    if btn(ui, "savefile", "保存 (Ctrl+S)", "Save (Ctrl+S)", false, true) { acts.push(Action::Save); }
                    if btn(ui, "saveall", "全部保存 (Ctrl+Alt+S)", "Save All (Ctrl+Alt+S)", false, true) { acts.push(Action::SaveAll); }
                    if btn(ui, "closefile", "关闭 (Ctrl+W)", "Close (Ctrl+W)", false, true) { acts.push(Action::Close); }
                    if btn(ui, "closeall", "关闭全部 (Ctrl+Shift+W)", "Close All (Ctrl+Shift+W)", false, true) { acts.push(Action::CloseAll); }
                    if btn(ui, "print", "打印... (Ctrl+P)", "Print... (Ctrl+P)", false, true) { acts.push(Action::Print); }
                    sep(ui);
                    if btn(ui, "cut", "剪切 (Ctrl+X)", "Cut (Ctrl+X)", false, true) { acts.push(Action::Cut); }
                    if btn(ui, "copy", "复制 (Ctrl+C)", "Copy (Ctrl+C)", false, true) { acts.push(Action::Copy); }
                    if btn(ui, "paste", "粘贴 (Ctrl+V)", "Paste (Ctrl+V)", false, true) { acts.push(Action::Paste); }
                    sep(ui);
                    if btn(ui, "undo", "撤销 (Ctrl+Z)", "Undo (Ctrl+Z)", false, true) { acts.push(Action::Undo); }
                    if btn(ui, "redo", "重做 (Ctrl+Y)", "Redo (Ctrl+Y)", false, true) { acts.push(Action::Redo); }
                    sep(ui);
                    if btn(ui, "find", "查找 (Ctrl+F)", "Find (Ctrl+F)", false, true) { acts.push(Action::Find); }
                    if btn(ui, "findreplace", "替换 (Ctrl+H)", "Replace (Ctrl+H)", false, true) { acts.push(Action::Replace); }
                    sep(ui);
                    if btn(ui, "zoomin", "放大 (Ctrl++)", "Zoom In (Ctrl++)", false, true) { acts.push(Action::ZoomIn); }
                    if btn(ui, "zoomout", "缩小 (Ctrl+-)", "Zoom Out (Ctrl+-)", false, true) { acts.push(Action::ZoomOut); }
                    sep(ui);
                    if btn(ui, "syncv", "同步垂直滚动", "Synchronize Vertical Scrolling", sync_v, true) { acts.push(Action::ToggleSyncV); }
                    if btn(ui, "synch", "同步水平滚动", "Synchronize Horizontal Scrolling", sync_h, true) { acts.push(Action::ToggleSyncH); }
                    sep(ui);
                    if btn(ui, "wrap", "自动换行", "Word Wrap", wrap_on, true) { acts.push(Action::ToggleWrap); }
                    if btn(ui, "allchars", "显示所有字符", "Show All Characters", all_chars, true) { acts.push(Action::ToggleAllChars); }
                    if btn(ui, "indentguide", "缩进参考线", "Indent Guide", indent_guide, true) { acts.push(Action::ToggleIndentGuide); }
                    if btn(ui, "docmap", "文档结构图", "Document Map", doc_map, true) { acts.push(Action::ToggleDocMap); }
                    if btn(ui, "doclist", "文档列表", "Document List", sidebar == Some(SidebarMode::Documents), true) {
                        if sidebar == Some(SidebarMode::Documents) { acts.push(Action::ToggleSidebar); } else { acts.push(Action::SetSidebar(SidebarMode::Documents)); }
                    }
                    if btn(ui, "funclist", "函数列表", "Function List", sidebar == Some(SidebarMode::Functions), true) {
                        if sidebar == Some(SidebarMode::Functions) { acts.push(Action::ToggleSidebar); } else { acts.push(Action::SetSidebar(SidebarMode::Functions)); }
                    }
                    if btn(ui, "filebrowser", "文件夹工作区", "Folder as Workspace", sidebar == Some(SidebarMode::Explorer), true) {
                        if sidebar == Some(SidebarMode::Explorer) { acts.push(Action::ToggleSidebar); } else { acts.push(Action::SetSidebar(SidebarMode::Explorer)); }
                    }
                    if btn(ui, "monitoring", "监控文件变化 (tail -f)", "Monitoring (tail -f)", monitoring, true) { acts.push(Action::ToggleMonitoring); }
                    sep(ui);
                    if btn(ui, "startrecord", "开始录制宏 (Ctrl+Shift+R)", "Start Recording Macro (Ctrl+Shift+R)", false, !recording) { acts.push(Action::ToggleMacroRecord); }
                    if btn(ui, "stoprecord", "停止录制宏 (Ctrl+Shift+R)", "Stop Recording Macro (Ctrl+Shift+R)", false, recording) { acts.push(Action::ToggleMacroRecord); }
                    if btn(ui, "playrecord", "播放宏 (Ctrl+Shift+P)", "Playback Macro (Ctrl+Shift+P)", false, has_macro && !recording) { acts.push(Action::PlayMacro); }
                    if btn(ui, "savrecord", "保存当前宏...", "Save Current Macro...", false, has_macro && !recording) { acts.push(Action::SaveMacro); }
                });
                let rect = ui.max_rect();
                ui.painter().hline(
                    rect.x_range(),
                    rect.bottom() - 0.5,
                    egui::Stroke::new(1.0_f32, ThemeSpec::c(theme.toolbar_border)),
                );
            });
        let now = ctx.input(|i| i.time);
        let had_acts = !acts.is_empty();
        for a in acts {
            self.handle_action(ctx, now, a);
        }
        if had_acts {
            self.refocus_editor_after_command(ctx);
        }
    }

    pub fn show_tabs(&mut self, ctx: &Context) {
        let lang = self.lang();
        let theme = self.theme;
        let tab_bg = ThemeSpec::c(theme.tab_bar_bg);
        let tabs: Vec<(String, bool)> = self
            .docs
            .iter()
            .map(|d| (self.display_title(d, lang), d.modified))
            .collect();
        let active = self.active;
        let mut select: Option<usize> = None;
        let mut close: Option<usize> = None;
        let mut close_others: Option<usize> = None;
        let mut acts: Vec<Action> = Vec::new();
        let tex = &self.icon_tex;
        egui::TopBottomPanel::top("dc_tabs")
            .exact_height(24.0)
            .frame(egui::Frame::NONE.fill(tab_bg).inner_margin(egui::Margin::symmetric(0, 0)))
            .show(ctx, |ui| {
                egui::ScrollArea::horizontal()
                    .id_salt("dc_tabs_scroll")
                    .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing.x = 0.0;
                            ui.add_space(1.0);
                            for (idx, (title, modified)) in tabs.iter().enumerate() {
                                let (resp, close_clicked) =
                                    tab_widget(ui, tex, title, *modified, idx == active, &theme);
                                if close_clicked {
                                    close = Some(idx);
                                } else if resp.clicked() {
                                    select = Some(idx);
                                }
                                if resp.middle_clicked() {
                                    close = Some(idx);
                                }
                                resp.context_menu(|ui| {
                                    ui.set_min_width(190.0);
                                    if mitem(ui, t(lang, "关闭", "Close"), "") {
                                        close = Some(idx);
                                        ui.close_menu();
                                    }
                                    if mitem(ui, t(lang, "关闭其他", "Close Others"), "") {
                                        close_others = Some(idx);
                                        ui.close_menu();
                                    }
                                    if mitem(ui, t(lang, "关闭全部", "Close All"), "") {
                                        acts.push(Action::CloseAll);
                                        ui.close_menu();
                                    }
                                    if mitem(ui, t(lang, "关闭已保存的文档", "Close Saved Tabs"), "") {
                                        acts.push(Action::CloseSaved);
                                        ui.close_menu();
                                    }
                                    ui.separator();
                                    if mitem(ui, t(lang, "保存", "Save"), "") {
                                        acts.push(Action::SaveTab(idx));
                                        ui.close_menu();
                                    }
                                    if mitem(ui, t(lang, "复制完整路径", "Copy Full Path"), "") {
                                        acts.push(Action::CopyFullPath(idx));
                                        ui.close_menu();
                                    }
                                    if mitem(ui, t(lang, "打开所在文件夹", "Open Containing Folder"), "") {
                                        acts.push(Action::OpenContainingFolder(idx));
                                        ui.close_menu();
                                    }
                                });
                            }
                        });
                    });
            });
        let now = ctx.input(|i| i.time);
        if let Some(idx) = close {
            self.request_close(idx, now);
        } else if let Some(keep) = close_others {
            let keep_id = self.docs.get(keep).map(|d| d.id);
            if let Some(kid) = keep_id {
                for idx in (0..self.docs.len()).rev() {
                    if self.docs[idx].id != kid && !self.docs[idx].modified {
                        self.close_doc_by_index(idx);
                    }
                }
                if let Some(pos) = self.docs.iter().position(|d| d.id == kid) {
                    self.switch_to(pos);
                }
            }
        } else if let Some(idx) = select {
            self.switch_to(idx);
        }
        for a in acts {
            self.handle_action(ctx, now, a);
        }
    }
}

fn tab_widget(
    ui: &mut egui::Ui,
    tex: &icons::IconTextures,
    title: &str,
    modified: bool,
    active: bool,
    theme: &ThemeSpec,
) -> (egui::Response, bool) {
    let font = egui::FontId::new(12.0, egui::FontFamily::Proportional);
    let text_color = if active {
        ThemeSpec::c(theme.text)
    } else {
        ThemeSpec::c(theme.muted)
    };
    let galley = ui
        .painter()
        .layout_no_wrap(title.to_string(), font.clone(), text_color);
    let title_w = galley.size().x.min(180.0);
    let width = 4.0 + 16.0 + 4.0 + title_w + 9.0 + 11.0 + 5.0;
    let (rect, resp) = ui.allocate_exact_size(egui::vec2(width, 24.0), egui::Sense::click());
    let painter = ui.painter_at(rect);
    let hovered = resp.hovered();
    let soft = ThemeSpec::c(theme.border).gamma_multiply(0.45);
    let bg = if active {
        ThemeSpec::c(theme.tab_active_bg)
    } else if hovered {
        ThemeSpec::c(theme.hover_bg)
    } else {
        ThemeSpec::c(theme.tab_bg)
    };
    painter.rect_filled(rect, 0.0, bg);
    if active {
        painter.rect_filled(
            egui::Rect::from_min_max(
                egui::pos2(rect.left(), rect.top() + 1.0),
                egui::pos2(rect.right(), rect.top() + 5.0),
            ),
            0.0,
            ThemeSpec::c(theme.tab_indicator),
        );
        painter.line_segment([rect.left_top(), rect.left_bottom()], egui::Stroke::new(1.0_f32, soft));
        painter.line_segment(
            [egui::pos2(rect.right() - 0.5, rect.top()), egui::pos2(rect.right() - 0.5, rect.bottom())],
            egui::Stroke::new(1.0_f32, ThemeSpec::c(theme.border)),
        );
    } else {
        painter.line_segment(
            [egui::pos2(rect.right() - 0.5, rect.top() + 4.0), egui::pos2(rect.right() - 0.5, rect.bottom())],
            egui::Stroke::new(1.0_f32, soft),
        );
    }
    let icon_rect = egui::Rect::from_min_size(
        egui::pos2(rect.left() + 4.0, rect.center().y - 8.0),
        egui::vec2(16.0, 16.0),
    );
    tex.paint(&painter, icon_rect, "savefile");
    if modified {
        painter.circle_filled(
            egui::pos2(icon_rect.right() - 2.0, icon_rect.bottom() - 2.0),
            2.6,
            egui::Color32::from_rgb(0xE8, 0x11, 0x23),
        );
    }
    let close_rect = egui::Rect::from_min_size(
        egui::pos2(rect.right() - 5.0 - 11.0, rect.center().y - 5.5),
        egui::vec2(11.0, 11.0),
    );
    let pointer = ui.input(|i| i.pointer.interact_pos());
    let over_close = pointer.map(|p| close_rect.contains(p)).unwrap_or(false);
    let title_x = rect.left() + 24.0;
    let title_clip = egui::Rect::from_min_max(
        egui::pos2(title_x, rect.top() + 2.0),
        egui::pos2((close_rect.left() - 4.0).max(title_x), rect.bottom()),
    );
    let text_y = rect.center().y - galley.size().y * 0.5;
    painter
        .with_clip_rect(title_clip)
        .galley(egui::pos2(title_x, text_y), galley, text_color);
    let hot = over_close && hovered;
    let close_bg = if hot {
        egui::Color32::from_rgb(0xC5, 0x0F, 0x1F)
    } else {
        egui::Color32::from_rgb(0xE8, 0x11, 0x23)
    };
    painter.rect_filled(close_rect, 0.0, close_bg);
    let c = close_rect.center();
    let cross = egui::Stroke::new(1.6_f32, egui::Color32::WHITE);
    painter.line_segment([egui::pos2(c.x - 2.5, c.y - 2.5), egui::pos2(c.x + 2.5, c.y + 2.5)], cross);
    painter.line_segment([egui::pos2(c.x + 2.5, c.y - 2.5), egui::pos2(c.x - 2.5, c.y + 2.5)], cross);
    let close_clicked = resp.clicked() && over_close;
    (resp, close_clicked)
}

impl DcNotepad {
    pub fn show_docmap(&mut self, ctx: &Context) {
        let theme = self.theme;
        let bg = ThemeSpec::c(theme.editor_bg);
        let Some(doc) = self.docs.get(self.active) else {
            return;
        };
        let total = doc.line_count().max(1);
        let cursor_line = doc.cursor_line.saturating_sub(1);
        let buckets = total.min(600);
        let mut map: Vec<(usize, usize)> = vec![(usize::MAX, 0); buckets];
        for (i, line) in doc.text.split('\n').enumerate() {
            let b = (i * buckets / total).min(buckets - 1);
            let mut cols = 0usize;
            let mut len = 0usize;
            let mut seen = false;
            for ch in line.chars() {
                if !seen {
                    match ch {
                        ' ' => {
                            cols += 1;
                            len += 1;
                            continue;
                        }
                        '\t' => {
                            let add = 4 - (cols % 4);
                            cols += add;
                            len += add;
                            continue;
                        }
                        _ => seen = true,
                    }
                }
                len += 1;
            }
            let e = &mut map[b];
            if e.0 == usize::MAX {
                e.0 = cols;
            }
            if len > e.1 {
                e.1 = len;
            }
        }
        let max_cols = map.iter().map(|(_, l)| *l).max().unwrap_or(1).max(60) as f32;
        let cur_bucket = (cursor_line * buckets / total).min(buckets - 1);
        let border = ThemeSpec::c(theme.border);
        let bar_col = ThemeSpec::c(theme.muted).gamma_multiply(0.6);
        let cur_col = ThemeSpec::c(theme.accent);
        let jump = egui::SidePanel::right("dc_docmap")
            .exact_width(140.0)
            .resizable(false)
            .frame(egui::Frame::NONE.fill(bg))
            .show(ctx, |ui| {
                let (rect, resp) =
                    ui.allocate_exact_size(ui.available_size(), egui::Sense::click());
                let painter = ui.painter_at(rect);
                painter.line_segment(
                    [rect.left_top(), rect.left_bottom()],
                    egui::Stroke::new(1.0_f32, border),
                );
                let inner = rect.shrink2(egui::vec2(8.0, 6.0));
                let bh = (inner.height() / buckets as f32).clamp(1.0, 12.0);
                for (i, (cols, len)) in map.iter().enumerate() {
                    if *len == 0 {
                        continue;
                    }
                    let y = inner.top() + i as f32 * bh;
                    if y > inner.bottom() {
                        break;
                    }
                    let x0 = inner.left() + (*cols as f32 / max_cols) * inner.width();
                    let w = inner.width() * (*len as f32 / max_cols);
                    let r = egui::Rect::from_min_size(
                        egui::Pos2::new(x0.min(inner.right() - 3.0), y),
                        egui::vec2(w.max(3.0), (bh * 0.6).max(1.0)),
                    )
                    .intersect(inner);
                    if r.width() > 0.0 && r.height() > 0.0 {
                        let color = if i == cur_bucket { cur_col } else { bar_col };
                        painter.rect_filled(r, 0.0, color);
                    }
                }
                if resp.clicked() {
                    resp.interact_pointer_pos().map(|pos| {
                        let frac =
                            ((pos.y - inner.top()) / inner.height().max(1.0)).clamp(0.0, 0.9999);
                        (frac * total as f32) as usize
                    })
                } else {
                    None
                }
            })
            .inner;
        if let Some(line) = jump {
            self.goto_line_in_doc(line + 1);
        }
    }

    pub fn show_status_bar(&mut self, ctx: &Context) {
        let now = ctx.input(|i| i.time);
        let lang = self.lang();
        let theme = self.theme;
        let mut acts: Vec<Action> = Vec::new();
        let info = self.active_doc().map(|d| {
            (
                d.cursor_line,
                d.cursor_col,
                d.cursor_char + 1,
                d.line_count(),
                d.char_len(),
                d.encoding,
                d.eol,
                d.syntax.clone(),
            )
        });
        let syntax_items: Vec<(String, String)> = self
            .syntax
            .language_names
            .iter()
            .map(|n| (self.syntax.display_name(n, lang).to_string(), n.clone()))
            .collect();
        let cur_enc = info.as_ref().map(|i| i.5);
        let cur_eol = info.as_ref().map(|i| i.6);
        let cur_syn = info.as_ref().map(|i| i.7.clone()).unwrap_or_default();
        let syn_label = syntax_items
            .iter()
            .find(|(_, id)| *id == cur_syn)
            .map(|(l, _)| l.clone())
            .unwrap_or_default();
        let type_label = if cur_syn == PLAIN_TEXT || syn_label.is_empty() {
            t(lang, "普通文本文件", "Normal text file").to_string()
        } else {
            syn_label
        };
        let mut left = type_label;
        let mut left_color = ThemeSpec::c(theme.text);
        if !self.status_message.is_empty() && now < self.status_until {
            left = self.status_message.clone();
            left_color = ThemeSpec::c(theme.accent);
        }
        let bg = ThemeSpec::c(theme.status_bg);
        let text_color = ThemeSpec::c(theme.text);
        let border = ThemeSpec::c(theme.border);
        egui::TopBottomPanel::bottom("dc_status_bar")
            .exact_height(25.0)
            .frame(
                egui::Frame::NONE
                    .fill(bg)
                    .inner_margin(egui::Margin::symmetric(0, 0)),
            )
            .show(ctx, |ui| {
                let full = ui.max_rect();
                ui.painter().hline(
                    full.x_range(),
                    full.top() + 0.5,
                    egui::Stroke::new(1.0_f32, border),
                );
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    let sep = |ui: &mut egui::Ui| {
                        let h = ui.available_height().max(12.0);
                        let (r, _) = ui.allocate_exact_size(egui::vec2(1.0, h), egui::Sense::hover());
                        ui.painter().line_segment(
                            [r.center_top(), r.center_bottom()],
                            egui::Stroke::new(1.0_f32, border),
                        );
                    };
                    ui.add_space(6.0);
                    ui.add(
                        egui::Label::new(RichText::new(&left).size(12.0).color(left_color)).truncate(),
                    );
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if let Some((line, col, pos, lines, chars, enc, eol, _)) = &info {
                            ui.add_space(6.0);
                            ui.label(RichText::new("INS").size(12.0).color(text_color));
                            ui.add_space(6.0);
                            sep(ui);
                            status_flat(ui, &theme, |ui| {
                                ui.menu_button(
                                    RichText::new(enc.short()).size(12.0).color(text_color),
                                    |ui| {
                                        ui.set_min_width(190.0);
                                        for e in TextEncoding::ALL {
                                            if mradio(ui, e.menu_label(lang), cur_enc == Some(e)) {
                                                acts.push(Action::SetEncoding(e));
                                                ui.close_menu();
                                            }
                                        }
                                    },
                                );
                            });
                            sep(ui);
                            status_flat(ui, &theme, |ui| {
                                ui.menu_button(
                                    RichText::new(eol.label(lang)).size(12.0).color(text_color),
                                    |ui| {
                                        ui.set_min_width(150.0);
                                        for e in [LineEnding::Crlf, LineEnding::Lf, LineEnding::Cr] {
                                            if mradio(ui, e.label(lang), cur_eol == Some(e)) {
                                                acts.push(Action::SetEol(e));
                                                ui.close_menu();
                                            }
                                        }
                                    },
                                );
                            });
                            sep(ui);
                            status_flat(ui, &theme, |ui| {
                                if ui
                                    .add(egui::Button::new(
                                        RichText::new(format!(
                                            "{} {}  {} {}  {} {}",
                                            t(lang, "行 :", "Ln :"),
                                            line,
                                            t(lang, "列 :", "Col :"),
                                            col,
                                            t(lang, "位置 :", "Pos :"),
                                            pos
                                        ))
                                        .size(12.0)
                                        .color(text_color),
                                    ))
                                    .on_hover_text(t(lang, "点击转到行 (Ctrl+G)", "Click to go to line (Ctrl+G)"))
                                    .clicked()
                                {
                                    acts.push(Action::GotoLine);
                                }
                            });
                            sep(ui);
                            ui.label(
                                RichText::new(format!(
                                    "{} {}  {} {}",
                                    t(lang, "长度 :", "length :"),
                                    chars,
                                    t(lang, "行数 :", "lines :"),
                                    lines
                                ))
                                .size(12.0)
                                .color(text_color),
                            );
                            ui.add_space(8.0);
                        }
                    });
                });
            });
        let now = ctx.input(|i| i.time);
        for a in acts {
            self.handle_action(ctx, now, a);
        }
    }

    pub fn show_find_panel(&mut self, ctx: &Context) {
        if !self.find_panel.open {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let panel_bg = ThemeSpec::c(theme.panel_bg);
        let accent = ThemeSpec::c(theme.accent);
        let border = ThemeSpec::c(theme.border);
        let mut cmds: Vec<&'static str> = Vec::new();
        let mut changed = false;
        egui::TopBottomPanel::bottom("dc_find_panel")
            .frame(
                egui::Frame::NONE
                    .fill(panel_bg)
                    .inner_margin(egui::Margin::symmetric(10, 6))
                    .stroke(egui::Stroke::new(1.0_f32, border.gamma_multiply(0.55))),
            )
            .show(ctx, |ui| {
                let fp = &mut self.find_panel;
                ui.spacing_mut().item_spacing.y = 4.0;
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.0;
                    let title = if fp.replace_mode {
                        t(lang, "替换", "Replace")
                    } else {
                        t(lang, "查找", "Find")
                    };
                    ui.add_sized(
                        [46.0, 22.0],
                        egui::Label::new(RichText::new(title).strong().size(12.5).color(accent)),
                    );
                    let r = ui
                        .add(
                            egui::TextEdit::singleline(&mut fp.find)
                                .id(egui::Id::new("dc_find_input"))
                                .desired_width(300.0)
                                .hint_text(t(lang, "输入要查找的文本", "Text to find")),
                        );
                    changed |= r.changed();
                    if fp.focus_find {
                        r.request_focus();
                        fp.focus_find = false;
                    }
                    if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        ui.input_mut(|i| {
                            i.consume_key(Modifiers::NONE, Key::Enter);
                        });
                        cmds.push("next");
                    }
                    if status_flat(ui, &theme, |ui| {
                        ui.button(RichText::new(t(lang, "上一个", "Previous")).size(12.0))
                    })
                    .clicked()
                    {
                        cmds.push("prev");
                    }
                    if status_flat(ui, &theme, |ui| {
                        ui.button(RichText::new(t(lang, "下一个", "Next")).size(12.0))
                    })
                    .clicked()
                    {
                        cmds.push("next");
                    }
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if status_flat(ui, &theme, |ui| ui.button(RichText::new("×").size(13.0)))
                            .on_hover_text(t(lang, "关闭查找栏 (Esc)", "Close find bar (Esc)"))
                            .clicked()
                        {
                            cmds.push("close");
                        }
                    });
                });
                if fp.replace_mode {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing.x = 5.0;
                        ui.add_sized(
                            [46.0, 22.0],
                            egui::Label::new(RichText::new(t(lang, "替换为", "With")).size(12.0).color(ThemeSpec::c(theme.muted))),
                        );
                        let r = ui
                            .add(
                                egui::TextEdit::singleline(&mut fp.replace)
                                    .id(egui::Id::new("dc_replace_input"))
                                    .desired_width(300.0)
                                    .hint_text(t(lang, "替换文本（正则可使用 $1）", "Replacement ($1 works with regex)")),
                            );
                        changed |= r.changed();
                        if status_flat(ui, &theme, |ui| {
                            ui.button(RichText::new(t(lang, "替换", "Replace")).size(12.0))
                        })
                        .clicked()
                        {
                            cmds.push("replace");
                        }
                        if status_flat(ui, &theme, |ui| {
                            ui.button(RichText::new(t(lang, "全部替换", "Replace All")).size(12.0))
                        })
                        .clicked()
                        {
                            cmds.push("replace_all");
                        }
                    });
                }
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.add_space(0.0);
                    changed |= ui
                        .checkbox(&mut fp.opts.match_case, RichText::new(t(lang, "区分大小写", "Match case")).size(12.0))
                        .changed();
                    changed |= ui
                        .checkbox(&mut fp.opts.whole_word, RichText::new(t(lang, "全词匹配", "Whole word")).size(12.0))
                        .changed();
                    changed |= ui
                        .checkbox(&mut fp.opts.regex, RichText::new(t(lang, "正则表达式", "Regular expression")).size(12.0))
                        .changed();
                    changed |= ui
                        .checkbox(&mut fp.opts.wrap_around, RichText::new(t(lang, "循环查找", "Wrap around")).size(12.0))
                        .changed();
                    if !fp.message.is_empty() {
                        ui.label(RichText::new(&fp.message).size(11.5).strong().color(accent));
                    }
                });
            });
        let now = ctx.input(|i| i.time);
        if changed {
            self.current_match = None;
            self.invalidate_active_highlight();
        }
        for c in cmds {
            match c {
                "next" => {
                    self.search_next(true, now);
                    self.find_panel.focus_find = true;
                }
                "prev" => {
                    self.search_next(false, now);
                    self.find_panel.focus_find = true;
                }
                "replace" => self.replace_one_clicked(now),
                "replace_all" => self.replace_all_clicked(now),
                "close" => {
                    self.find_panel.open = false;
                    self.current_match = None;
                    self.invalidate_active_highlight();
                }
                _ => {}
            }
        }
    }

    pub fn show_fif_results(&mut self, ctx: &Context) {
        if !self.fif.results_open {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let border = ThemeSpec::c(theme.border);
        let muted = ThemeSpec::c(theme.muted);
        let text_color = ThemeSpec::c(theme.text);
        let gutter_bg = ThemeSpec::c(theme.gutter_bg);
        let hits = &self.fif.result.hits;
        let hit_count = hits.len();
        let mut files: Vec<&Path> = Vec::new();
        for h in hits {
            if files.last().map(|p| *p != h.path.as_path()).unwrap_or(true) {
                files.push(h.path.as_path());
            }
        }
        let file_count = files.len();
        let mut close = false;
        let mut hit_open: Option<(PathBuf, usize)> = None;
        egui::TopBottomPanel::bottom("dc_fif_results")
            .resizable(true)
            .default_height(190.0)
            .min_height(80.0)
            .frame(
                egui::Frame::NONE
                    .fill(ThemeSpec::c(theme.panel_bg))
                    .inner_margin(egui::Margin::same(0))
                    .stroke(egui::Stroke::new(1.0_f32, border.gamma_multiply(0.55))),
            )
            .show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 26.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let r = ui.max_rect();
                        ui.painter().rect_filled(r, 0.0, gutter_bg);
                        ui.painter().line_segment(
                            [r.left_bottom(), r.right_bottom()],
                            egui::Stroke::new(1.0_f32, border.gamma_multiply(0.6)),
                        );
                        ui.add_space(8.0);
                        ui.label(
                            RichText::new(t(lang, "搜索结果", "Search Results"))
                                .strong()
                                .size(12.5)
                                .color(text_color),
                        );
                        ui.add_space(6.0);
                        let summary = format!(
                            "{}: {}   ·   {}: {}",
                            t(lang, "匹配", "Matches"),
                            hit_count,
                            t(lang, "文件", "Files"),
                            file_count
                        );
                        ui.label(RichText::new(summary).size(11.5).color(muted));
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(4.0);
                            if status_flat(ui, &theme, |ui| ui.button(RichText::new("×").size(13.0)))
                                .on_hover_text(t(lang, "关闭搜索结果", "Close search results"))
                                .clicked()
                            {
                                close = true;
                            }
                        });
                    },
                );
                egui::ScrollArea::both()
                    .id_salt("dc_fif_results_scroll")
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(4.0);
                        if hits.is_empty() {
                            ui.horizontal(|ui| {
                                ui.add_space(10.0);
                                ui.label(
                                    RichText::new(t(lang, "（尚无结果）", "(no results yet)"))
                                        .size(12.0)
                                        .color(muted),
                                );
                            });
                        }
                        let mut last_path: Option<&Path> = None;
                        for hit in hits {
                            let is_new_file = last_path.map(|p| p != hit.path.as_path()).unwrap_or(true);
                            if is_new_file {
                                last_path = Some(hit.path.as_path());
                                let path_text = hit.path.display().to_string();
                                let resp = icons::sidebar_row(ui, Icon::File, &path_text, &theme, false, 6.0, true)
                                    .on_hover_text(path_text.clone());
                                if resp.clicked() {
                                    hit_open = Some((hit.path.clone(), hit.line));
                                }
                            }
                            let line_preview = hit.line_text.trim();
                            let label = format!("{}:  {}", hit.line, line_preview);
                            ui.horizontal(|ui| {
                                ui.add_space(22.0);
                                if status_flat(ui, &theme, |ui| {
                                    ui.button(RichText::new(&label).size(12.0))
                                })
                                .clicked()
                                {
                                    hit_open = Some((hit.path.clone(), hit.line));
                                }
                            });
                        }
                    });
            });
        if close {
            self.fif.results_open = false;
        }
        if let Some((path, line)) = hit_open {
            self.open_path(path, Some(line));
        }
    }

    pub fn show_run_console(&mut self, ctx: &Context) {
        if !self.run_open {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let accent = ThemeSpec::c(theme.accent);
        let border = ThemeSpec::c(theme.border);
        let gutter_bg = ThemeSpec::c(theme.gutter_bg);
        let text_color = ThemeSpec::c(theme.text);
        let mut close = false;
        let mut clear = false;
        let mut rerun = false;
        egui::TopBottomPanel::bottom("dc_run_console")
            .resizable(true)
            .default_height(160.0)
            .min_height(70.0)
            .frame(
                egui::Frame::NONE
                    .fill(ThemeSpec::c(theme.panel_bg))
                    .inner_margin(egui::Margin::same(0))
                    .stroke(egui::Stroke::new(1.0_f32, border.gamma_multiply(0.55))),
            )
            .show(ctx, |ui| {
                ui.allocate_ui_with_layout(
                    egui::vec2(ui.available_width(), 26.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let r = ui.max_rect();
                        ui.painter().rect_filled(r, 0.0, gutter_bg);
                        ui.painter().line_segment(
                            [r.left_bottom(), r.right_bottom()],
                            egui::Stroke::new(1.0_f32, border.gamma_multiply(0.6)),
                        );
                        ui.add_space(8.0);
                        ui.label(RichText::new(t(lang, "命令输出", "Command Output")).strong().size(12.5).color(text_color));
                        if !self.run_status.is_empty() {
                            ui.add_space(4.0);
                            ui.label(RichText::new(&self.run_status).size(11.5).color(accent));
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            ui.add_space(4.0);
                            if status_flat(ui, &theme, |ui| ui.button(RichText::new("×").size(13.0)))
                                .on_hover_text(t(lang, "关闭输出面板", "Close output panel"))
                                .clicked()
                            {
                                close = true;
                            }
                            if status_flat(ui, &theme, |ui| {
                                ui.button(RichText::new(t(lang, "清空", "Clear")).size(12.0))
                            })
                            .clicked()
                            {
                                clear = true;
                            }
                            if status_flat(ui, &theme, |ui| {
                                ui.button(RichText::new(t(lang, "重新运行", "Run Again")).size(12.0))
                            })
                            .clicked()
                            {
                                rerun = true;
                            }
                        });
                    },
                );
                egui::ScrollArea::vertical()
                    .id_salt("dc_run_scroll")
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.add_space(8.0);
                            ui.vertical(|ui| {
                                if self.run_output.is_empty() {
                                    ui.label(
                                        RichText::new(t(lang, "（无输出）", "(no output)"))
                                            .size(12.0)
                                            .color(ThemeSpec::c(theme.muted)),
                                    );
                                } else {
                                    ui.label(RichText::new(&self.run_output).monospace().size(12.5).color(text_color));
                                }
                            });
                        });
                    });
            });
        if close { self.run_open = false; }
        if clear { self.run_output.clear(); self.run_status.clear(); }
        if rerun { self.execute_run_command(); }
    }

    pub fn show_sidebar(&mut self, ctx: &Context) {
        let Some(mode) = self.sidebar.mode else {
            return;
        };
        let lang = self.lang();
        let theme = self.theme;
        let now = ctx.input(|i| i.time);
        let active = self.active;
        let panel_bg = ThemeSpec::c(theme.panel_bg);
        let border = ThemeSpec::c(theme.border);
        let text_color = ThemeSpec::c(theme.text);
        let muted = ThemeSpec::c(theme.muted);
        let accent = ThemeSpec::c(theme.accent);

        let mut acts: Vec<Action> = Vec::new();
        let mut open_file: Option<PathBuf> = None;
        let mut switch_to: Option<usize> = None;
        let mut close_idx: Option<usize> = None;
        let mut goto_line: Option<usize> = None;

        let mut expanded = self.sidebar.explorer.expanded.clone();
        let root = self.sidebar.explorer.root.clone();
        let selected = self.sidebar.explorer.selected.clone();
        let docs: Vec<(usize, String, bool)> = self
            .docs
            .iter()
            .enumerate()
            .map(|(i, d)| (i, d.title.clone(), d.modified))
            .collect();
        let functions: Vec<(usize, String)> = if mode == SidebarMode::Functions {
            if let Some(doc) = self.docs.get(self.active) {
                let key = (doc.id, doc.revision);
                let stale = match &self.function_cache {
                    Some((id, rev, _)) => *id != key.0 || *rev != key.1,
                    None => true,
                };
                if stale {
                    let list = crate::syntax::extract_functions(&doc.syntax, &doc.text);
                    self.function_cache = Some((key.0, key.1, list));
                }
                self.function_cache
                    .as_ref()
                    .map(|c| c.2.iter().map(|f| (f.line, f.name.clone())).collect())
                    .unwrap_or_default()
            } else {
                Vec::new()
            }
        } else {
            Vec::new()
        };

        egui::SidePanel::left("dc_sidebar")
            .resizable(true)
            .default_width(240.0)
            .min_width(170.0)
            .max_width(460.0)
            .frame(
                egui::Frame::NONE
                    .fill(panel_bg)
                    .stroke(egui::Stroke::new(1.0_f32, border.gamma_multiply(0.65)))
                    .inner_margin(egui::Margin::symmetric(0, 0)),
            )
            .show(ctx, |ui| {
                ui.add_space(3.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 10.0;
                    ui.add_space(4.0);
                    let mut tab = |ui: &mut egui::Ui, m: SidebarMode, label: &str| {
                        let on = mode == m;
                        let color = if on { accent } else { text_color };
                        let resp = ui.add(
                            egui::Button::new(RichText::new(label).size(12.0).strong().color(color))
                                .frame(false)
                                .min_size(egui::vec2(0.0, 24.0)),
                        );
                        if on {
                            let r = resp.rect;
                            ui.painter().line_segment(
                                [
                                    egui::Pos2::new(r.left() + 4.0, r.bottom() - 1.0),
                                    egui::Pos2::new(r.right() - 4.0, r.bottom() - 1.0),
                                ],
                                egui::Stroke::new(2.0_f32, accent),
                            );
                        }
                        if resp.clicked() && !on {
                            acts.push(Action::SetSidebar(m));
                        }
                    };
                    tab(ui, SidebarMode::Explorer, t(lang, "文件夹", "Folder"));
                    tab(ui, SidebarMode::Documents, t(lang, "文档", "Docs"));
                    tab(ui, SidebarMode::Functions, t(lang, "函数", "Funcs"));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.add_space(4.0);
                        if ui
                            .add(egui::Button::new(RichText::new("×").size(13.0)).frame(false))
                            .on_hover_text(t(lang, "隐藏侧边栏", "Hide sidebar"))
                            .clicked()
                        {
                            acts.push(Action::ToggleSidebar);
                        }
                    });
                });
                ui.painter().line_segment(
                    [
                        egui::Pos2::new(ui.max_rect().left(), ui.cursor().top() + 1.0),
                        egui::Pos2::new(ui.max_rect().right(), ui.cursor().top() + 1.0),
                    ],
                    egui::Stroke::new(1.0_f32, border.gamma_multiply(0.55)),
                );
                ui.add_space(3.0);
                match mode {
                    SidebarMode::Explorer => match &root {
                        None => {
                            ui.add_space(14.0);
                            ui.vertical_centered(|ui| {
                                ui.label(RichText::new(t(lang, "未打开文件夹", "No folder opened")).size(12.0).color(muted));
                                ui.add_space(6.0);
                                if ui.button(t(lang, "打开文件夹...", "Open Folder...")).clicked() {
                                    acts.push(Action::OpenFolder);
                                }
                            });
                        }
                        Some(root_path) => {
                            ui.horizontal(|ui| {
                                ui.add_space(8.0);
                                let (r, _) = ui.allocate_exact_size(egui::vec2(14.0, 14.0), egui::Sense::hover());
                                icons::paint_icon(
                                    ui.painter(),
                                    r,
                                    Icon::FolderOpen,
                                    ThemeSpec::c(theme.muted),
                                    accent,
                                );
                                ui.add_space(2.0);
                                let name = root_path
                                    .file_name()
                                    .and_then(|n| n.to_str())
                                    .map(|s| s.to_string())
                                    .unwrap_or_else(|| root_path.display().to_string());
                                ui.add(
                                    egui::Label::new(RichText::new(name).strong().size(12.5).color(text_color))
                                        .truncate(),
                                )
                                .on_hover_text(root_path.display().to_string());
                                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                    ui.add_space(3.0);
                                    if status_flat(ui, &theme, |ui| {
                                        ui.button(RichText::new(t(lang, "打开", "Open")).size(11.0))
                                    })
                                    .on_hover_text(t(lang, "打开其他文件夹为工作区", "Open another folder"))
                                    .clicked()
                                    {
                                        acts.push(Action::OpenFolder);
                                    }
                                    if status_flat(ui, &theme, |ui| {
                                        ui.button(RichText::new(t(lang, "刷新", "Refresh")).size(11.0))
                                    })
                                    .on_hover_text(t(lang, "重新读取文件夹", "Reload folder tree"))
                                    .clicked()
                                    {
                                        expanded.clear();
                                    }
                                });
                            });
                            ui.add_space(2.0);
                            let root_for_tree = root_path.clone();
                            egui::ScrollArea::both()
                                .id_salt("dc_sidebar_explorer")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.add_space(2.0);
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    dir_tree_ui(
                                        ui,
                                        &root_for_tree,
                                        0,
                                        &mut expanded,
                                        &selected,
                                        &mut open_file,
                                        &theme,
                                    );
                                });
                        }
                    },
                    SidebarMode::Documents => {
                        egui::ScrollArea::vertical()
                            .id_salt("dc_sidebar_docs")
                            .auto_shrink([false, false])
                            .show(ui, |ui| {
                                if docs.is_empty() {
                                    ui.add_space(14.0);
                                    ui.vertical_centered(|ui| {
                                        ui.label(RichText::new(t(lang, "没有打开的文档", "No open documents")).size(12.0).color(muted));
                                    });
                                }
                                ui.add_space(2.0);
                                ui.spacing_mut().item_spacing.y = 1.0;
                                for (idx, title, modified) in &docs {
                                    let label = if *modified {
                                        format!("{} *", title)
                                    } else {
                                        title.clone()
                                    };
                                    let is_active = *idx == active;
                                    let resp = icons::sidebar_row(ui, Icon::File, &label, &theme, is_active, 4.0, is_active)
                                        .on_hover_text(title)
                                        .on_hover_text(t(lang, "右键：关闭文档", "Right-click: close tab"));
                                    if resp.clicked() {
                                        switch_to = Some(*idx);
                                    }
                                    resp.context_menu(|ui| {
                                        if ui.button(t(lang, "关闭", "Close")).clicked() {
                                            close_idx = Some(*idx);
                                            ui.close_menu();
                                        }
                                    });
                                }
                            });
                    }
                    SidebarMode::Functions => {
                        if functions.is_empty() {
                            ui.add_space(14.0);
                            ui.vertical_centered(|ui| {
                                ui.label(
                                    RichText::new(t(
                                        lang,
                                        "当前文档未提取到函数（支持 Rust/Python/JS/TS/Go/C/C++/Java/C#/PHP 等）",
                                        "No functions found (supports Rust/Python/JS/TS/Go/C/C++/Java/C#/PHP, ...)",
                                    ))
                                    .size(12.0)
                                    .color(muted),
                                );
                            });
                        } else {
                            egui::ScrollArea::vertical()
                                .id_salt("dc_sidebar_funcs")
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.add_space(2.0);
                                    ui.spacing_mut().item_spacing.y = 1.0;
                                    for (line, name) in &functions {
                                        let label = format!("{}  :{}", name, line + 1);
                                        let resp = icons::sidebar_row(ui, Icon::Function, &label, &theme, false, 4.0, false)
                                            .on_hover_text(t(lang, "转到函数", "Go to function"));
                                        if resp.clicked() {
                                            goto_line = Some(line + 1);
                                        }
                                    }
                                });
                        }
                    }
                }
            });

        self.sidebar.explorer.expanded = expanded;
        if let Some(p) = open_file {
            self.sidebar.explorer.selected = Some(p.clone());
            self.open_path(p, None);
        }
        if let Some(idx) = switch_to {
            self.switch_to(idx);
        }
        if let Some(idx) = close_idx {
            self.request_close(idx, now);
        }
        if let Some(line) = goto_line {
            self.goto_line_in_doc(line);
        }
        for a in acts {
            self.handle_action(ctx, now, a);
        }
    }
}

fn dir_tree_ui(
    ui: &mut egui::Ui,
    dir: &Path,
    depth: usize,
    expanded: &mut std::collections::HashSet<PathBuf>,
    selected: &Option<PathBuf>,
    open_file: &mut Option<PathBuf>,
    theme: &ThemeSpec,
) {
    if depth > 16 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<(PathBuf, bool)> = rd
        .filter_map(|e| e.ok())
        .map(|e| {
            let p = e.path();
            let is_dir = p.is_dir();
            (p, is_dir)
        })
        .collect();
    entries.sort_by(|a, b| {
        b.1.cmp(&a.1).then_with(|| {
            let an = a.0.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            let bn = b.0.file_name().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();
            an.cmp(&bn)
        })
    });
    for (path, is_dir) in entries {
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("?")
            .to_string();
        let full = path.display().to_string();
        if is_dir {
            let is_open = expanded.contains(&path);
            let icon = if is_open { Icon::FolderOpen } else { Icon::Folder };
            let resp = icons::sidebar_row(ui, icon, &name, theme, is_open, depth as f32 * 13.0 + 4.0, is_open)
                .on_hover_text(&full);
            if resp.clicked() {
                if is_open {
                    expanded.remove(&path);
                } else {
                    expanded.insert(path.clone());
                }
            }
            if is_open {
                dir_tree_ui(ui, &path, depth + 1, expanded, selected, open_file, theme);
            }
        } else {
            let is_sel = selected.as_ref().map(|s| s == &path).unwrap_or(false);
            let resp = icons::sidebar_row(ui, Icon::File, &name, theme, is_sel, depth as f32 * 13.0 + 19.0, false)
                .on_hover_text(&full);
            if resp.clicked() {
                *open_file = Some(path.clone());
            }
        }
    }
}

impl DcNotepad {
    pub fn show_dialogs(&mut self, ctx: &Context, now: f64) {
        self.show_close_confirm(ctx, now);
        self.show_goto_dialog(ctx);
        self.show_word_count_dialog(ctx);
        self.show_about_dialog(ctx);
        self.show_run_dialog(ctx);
        self.show_prefs_dialog(ctx);
        self.show_fif_dialog(ctx);
        if !self.is_modal_open() && ctx.memory(|m| m.focused().is_none()) {
            self.refocus_editor_after_command(ctx);
        }
    }

    fn show_close_confirm(&mut self, ctx: &Context, now: f64) {
        let Some(pc) = self.pending_close else {
            return;
        };
        let lang = self.lang();
        let title = if pc.exit {
            format!("{} {}", t(lang, "退出", "Exit"), APP_NAME)
        } else {
            let name = self
                .docs
                .iter()
                .find(|d| d.id == pc.doc_id)
                .map(|d| d.title.clone())
                .unwrap_or_default();
            format!("{} — {}", t(lang, "保存更改", "Save changes"), name)
        };
        let mut action: Option<u8> = None;
        egui::Window::new(title)
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .show(ctx, |ui| {
                ui.add_space(4.0);
                let msg = if pc.exit {
                    t(
                        lang,
                        "有尚未保存的文档，退出前是否保存？",
                        "There are unsaved documents. Save before exiting?",
                    )
                } else {
                    t(
                        lang,
                        "此文档已修改，关闭前是否保存？",
                        "This document has unsaved changes. Save before closing?",
                    )
                };
                ui.label(msg);
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button(t(lang, "保存", "Save")).clicked() {
                        action = Some(1);
                    }
                    if ui.button(t(lang, "不保存", "Don't Save")).clicked() {
                        action = Some(2);
                    }
                    if ui.button(t(lang, "取消", "Cancel")).clicked() {
                        action = Some(0);
                    }
                });
            });
        match action {
            Some(1) => self.confirm_close_save(ctx, now),
            Some(2) => self.confirm_close_discard(ctx),
            Some(0) => self.pending_close = None,
            _ => {}
        }
    }

    fn show_goto_dialog(&mut self, ctx: &Context) {
        if !self.show_goto {
            return;
        }
        let lang = self.lang();
        let max_line = self.active_doc().map(|d| d.line_count()).unwrap_or(0);
        let mut goto = self.goto_input.clone();
        let mut focus = self.goto_focus;
        self.goto_focus = false;
        let mut submit = false;
        let mut cancel = false;
        egui::Window::new(t(lang, "转到行", "Go to Line"))
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .show(ctx, |ui| {
                ui.label(format!(
                    "{} (1 - {})",
                    t(lang, "输入行号", "Line number"),
                    max_line
                ));
                let r = ui.add(
                    egui::TextEdit::singleline(&mut goto)
                        .id(egui::Id::new("dc_goto_input"))
                        .desired_width(170.0),
                );
                if focus {
                    let id = egui::Id::new("dc_goto_input");
                    let len = goto.chars().count();
                    let mut st = egui::widgets::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                    st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(len),
                    )));
                    st.store(ui.ctx(), id);
                    r.request_focus();
                    focus = false;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ui.input_mut(|i| {
                        i.consume_key(Modifiers::NONE, Key::Enter);
                    });
                    submit = true;
                }
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    cancel = true;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(t(lang, "转到", "Go")).clicked() {
                        submit = true;
                    }
                    if ui.button(t(lang, "取消", "Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        self.goto_input = goto;
        if submit {
            if let Ok(n) = self.goto_input.trim().parse::<usize>() {
                if n >= 1 {
                    self.goto_line_in_doc(n);
                }
            }
            self.show_goto = false;
        } else if cancel {
            self.show_goto = false;
        }
    }

    fn show_word_count_dialog(&mut self, ctx: &Context) {
        if !self.show_word_count {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let stats = self.active_doc().map(|d| {
            let text = &d.text;
            let chars = text.chars().count();
            let chars_no_ws = text.chars().filter(|c| !c.is_whitespace()).count();
            let words = text.split_whitespace().count();
            let cjk = text
                .chars()
                .filter(|c| {
                    let u = *c as u32;
                    (0x3400..=0x4DBF).contains(&u) || (0x4E00..=0x9FFF).contains(&u)
                })
                .count();
            let lines = d.line_count();
            let bytes = text.len();
            let (a, b) = d.selected_char_range();
            let sel: String = text.chars().skip(a).take(b.saturating_sub(a)).collect();
            let sel_chars = sel.chars().count();
            let sel_words = sel.split_whitespace().count();
            (
                lines, words, cjk, chars, chars_no_ws, bytes, sel_chars, sel_words,
            )
        });
        let mut open = true;
        let mut close_clicked = false;
        egui::Window::new(t(lang, "字数统计", "Word Count"))
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .open(&mut open)
            .show(ctx, |ui| {
                if let Some((lines, words, cjk, chars, chars_no_ws, bytes, sel_chars, sel_words)) = stats {
                    egui::Grid::new("dc_wc_grid")
                        .num_columns(2)
                        .spacing([28.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(t(lang, "行数", "Lines"));
                            ui.label(RichText::new(lines.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "单词数", "Words"));
                            ui.label(RichText::new(words.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "中文字符", "CJK characters"));
                            ui.label(RichText::new(cjk.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "字符数（含空白）", "Characters (with spaces)"));
                            ui.label(RichText::new(chars.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "字符数（不含空白）", "Characters (no spaces)"));
                            ui.label(RichText::new(chars_no_ws.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "字节数", "Bytes"));
                            ui.label(RichText::new(bytes.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "选中字符", "Selected characters"));
                            ui.label(RichText::new(sel_chars.to_string()).strong());
                            ui.end_row();
                            ui.label(t(lang, "选中单词", "Selected words"));
                            ui.label(RichText::new(sel_words.to_string()).strong());
                            ui.end_row();
                        });
                } else {
                    ui.label(RichText::new(t(lang, "没有打开的文档", "No open document")).color(ThemeSpec::c(theme.muted)));
                }
                ui.add_space(8.0);
                ui.vertical_centered(|ui| {
                    if ui.button(t(lang, "关闭", "Close")).clicked() {
                        close_clicked = true;
                    }
                });
            });
        if close_clicked {
            open = false;
        }
        if !open {
            self.show_word_count = false;
        }
    }

    fn show_about_dialog(&mut self, ctx: &Context) {
        if !self.show_about {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let mut open = true;
        let mut close_clicked = false;
        egui::Window::new(format!("{} {}", t(lang, "关于", "About"), APP_NAME))
            .collapsible(false)
            .resizable(false)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(460.0);
                ui.vertical_centered(|ui| {
                    ui.add_space(6.0);
                    ui.label(RichText::new(APP_NAME).size(24.0).strong());
                    ui.label(
                        RichText::new(format!("{} {}", t(lang, "版本", "Version"), APP_VERSION))
                            .size(12.0)
                            .color(ThemeSpec::c(theme.muted)),
                    );
                    ui.add_space(6.0);
                    ui.label(t(
                        lang,
                        "一款使用 Rust 开发的开源文本与源代码编辑器，功能参考经典 Notepad++。",
                        "An open-source Rust text and source code editor with a Notepad++-style feature set.",
                    ));
                    ui.add_space(10.0);
                });
                egui::Grid::new("dc_about_grid")
                    .num_columns(2)
                    .spacing([14.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(RichText::new(t(lang, "作者", "Author")).strong());
                        ui.label(lang.pick(i18n::AUTHOR_CN, i18n::AUTHOR_EN));
                        ui.end_row();
                        ui.label(RichText::new(t(lang, "官方网站", "Website")).strong());
                        ui.hyperlink_to(i18n::WEBSITE, i18n::WEBSITE);
                        ui.end_row();
                        ui.label(RichText::new("GitHub").strong());
                        ui.hyperlink_to(i18n::GITHUB_URL, i18n::GITHUB_URL);
                        ui.end_row();
                        ui.label(RichText::new("Gitee").strong());
                        ui.hyperlink_to(i18n::GITEE_URL, i18n::GITEE_URL);
                        ui.end_row();
                        ui.label(RichText::new(t(lang, "开源协议", "License")).strong());
                        ui.label("GPL-3.0-or-later");
                        ui.end_row();
                        ui.label(RichText::new(t(lang, "参考项目", "Reference")).strong());
                        ui.hyperlink_to("Notepad++", i18n::NPP_URL);
                        ui.end_row();
                    });
                ui.add_space(10.0);
                ui.vertical_centered(|ui| {
                    ui.label(
                        RichText::new(t(
                            lang,
                            "界面语言：简体中文 / English，可在「设置 → 界面语言」中切换。",
                            "UI language: 简体中文 / English — switchable via Settings → UI Language.",
                        ))
                        .size(12.0)
                        .color(ThemeSpec::c(theme.muted)),
                    );
                    ui.add_space(8.0);
                    if ui.button(t(lang, "关闭", "Close")).clicked() {
                        close_clicked = true;
                    }
                });
            });
        if close_clicked {
            open = false;
        }
        if !open {
            self.show_about = false;
        }
    }

    fn show_run_dialog(&mut self, ctx: &Context) {
        if !self.show_run {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let history: Vec<String> = self.settings.run_history.clone();
        let mut open = true;
        let mut focus = self.run_focus;
        self.run_focus = false;
        let mut submitted = false;
        let mut cancel = false;
        egui::Window::new(t(lang, "运行命令", "Run Command"))
            .collapsible(false)
            .resizable(true)
            .default_width(560.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .open(&mut open)
            .show(ctx, |ui| {
                ui.label(
                    RichText::new(t(
                        lang,
                        "在当前文档所在目录执行命令（等同于 Notepad++ 的 F5）：",
                        "Run a command in the current document's folder (Notepad++ F5):",
                    ))
                    .size(12.0),
                );
                ui.add_space(4.0);
                let r = ui.add(
                    egui::TextEdit::singleline(&mut self.run_input)
                        .id(egui::Id::new("dc_run_input"))
                        .desired_width(f32::INFINITY)
                        .hint_text(t(lang, "例如: cmd /c dir 或 python --version", "e.g. cmd /c dir or python --version")),
                );
                if focus {
                    let id = egui::Id::new("dc_run_input");
                    let len = self.run_input.chars().count();
                    let mut st = egui::widgets::text_edit::TextEditState::load(ui.ctx(), id).unwrap_or_default();
                    st.cursor.set_char_range(Some(egui::text::CCursorRange::two(
                        egui::text::CCursor::new(0),
                        egui::text::CCursor::new(len),
                    )));
                    st.store(ui.ctx(), id);
                    r.request_focus();
                    focus = false;
                }
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    ui.input_mut(|i| {
                        i.consume_key(Modifiers::NONE, Key::Enter);
                    });
                    submitted = true;
                }
                if ui.input(|i| i.key_pressed(Key::Escape)) {
                    cancel = true;
                }
                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    if ui.button(t(lang, "运行", "Run")).clicked() {
                        submitted = true;
                    }
                    if ui.button(t(lang, "取消", "Cancel")).clicked() {
                        cancel = true;
                    }
                });
                ui.add_space(8.0);
                ui.separator();
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(t(lang, "可用变量:", "Variables:"))
                            .strong()
                            .size(11.5)
                            .color(ThemeSpec::c(theme.muted)),
                    );
                });
                ui.label(
                    RichText::new("$(FULL_CURRENT_PATH)  $(CURRENT_DIRECTORY)  $(FILE_NAME)  $(NAME_PART)  $(EXT_PART)  $(CURRENT_WORD)  $(CURRENT_LINE)  $(CURRENT_COLUMN)")
                        .monospace()
                        .size(11.0)
                        .color(ThemeSpec::c(theme.muted)),
                );
                if !history.is_empty() {
                    ui.add_space(6.0);
                    ui.label(
                        RichText::new(t(lang, "历史记录（点击填入）:", "History (click to fill):"))
                            .strong()
                            .size(11.5)
                            .color(ThemeSpec::c(theme.muted)),
                    );
                    ui.add_space(2.0);
                    egui::ScrollArea::vertical()
                        .id_salt("dc_run_history")
                        .max_height(140.0)
                        .auto_shrink([false, true])
                        .show(ui, |ui| {
                            ui.spacing_mut().item_spacing.y = 1.0;
                            for cmd in history.iter().take(12) {
                                let one_line: String = cmd.chars().take(120).collect();
                                if status_flat(ui, &theme, |ui| {
                                    ui.button(RichText::new(one_line).monospace().size(11.5))
                                })
                                .on_hover_text(cmd)
                                .clicked()
                                {
                                    self.run_input = cmd.clone();
                                }
                            }
                        });
                }
            });
        if submitted {
            self.show_run = false;
            self.execute_run_command();
            open = false;
        } else if cancel {
            open = false;
        }
        if !open {
            self.show_run = false;
        }
    }

    fn show_prefs_dialog(&mut self, ctx: &Context) {
        if !self.show_prefs {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let cur_lang = self.settings.lang;
        let cur_theme_id = self.theme.id;
        let mut font_size = self.settings.editor_font_size;
        let mut tab_size = self.settings.tab_size;
        let mut use_spaces = self.settings.use_spaces;
        let mut word_wrap = self.settings.word_wrap;
        let mut show_line_numbers = self.settings.show_line_numbers;
        let mut highlight_current_line = self.settings.highlight_current_line;
        let mut auto_indent = self.settings.auto_indent;
        let mut bracket_match = self.settings.bracket_match;
        let mut restore_session = self.settings.restore_session;
        let mut always_on_top = self.settings.always_on_top;
        let mut show_toolbar = self.settings.show_toolbar;
        let mut show_status_bar = self.settings.show_status_bar;
        let mut open = true;
        let mut ok = false;
        let mut cancel = false;
        let mut apply = false;
        let mut new_lang: Option<Lang> = self.prefs_lang;
        let mut new_theme: Option<String> = self.prefs_theme.clone();
        let mut tab = self.prefs_tab.min(2);
        let accent = ThemeSpec::c(theme.accent);
        let text_color = ThemeSpec::c(theme.text);
        let muted = ThemeSpec::c(theme.muted);
        let eff_lang = new_lang.unwrap_or(cur_lang);
        let eff_theme_id: String = new_theme.clone().unwrap_or_else(|| cur_theme_id.to_string());
        let eff_theme_name = crate::theme::theme_by_id(&eff_theme_id).name(lang);

        egui::Window::new(t(lang, "首选项", "Preferences"))
            .collapsible(false)
            .resizable(false)
            .default_width(450.0)
            .pivot(egui::Align2::CENTER_CENTER)
            .default_pos(ctx.screen_rect().center())
            .open(&mut open)
            .show(ctx, |ui| {
                ui.set_min_width(430.0);
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 12.0;
                    let mut tab_btn = |ui: &mut egui::Ui, idx: usize, label: &str| {
                        let on = tab == idx;
                        let resp = ui.add(
                            egui::Button::new(
                                RichText::new(label)
                                    .size(12.5)
                                    .strong()
                                    .color(if on { accent } else { text_color }),
                            )
                            .frame(false)
                            .min_size(egui::vec2(0.0, 26.0)),
                        );
                        if on {
                            let r = resp.rect;
                            ui.painter().line_segment(
                                [
                                    egui::Pos2::new(r.left() + 4.0, r.bottom() - 1.0),
                                    egui::Pos2::new(r.right() - 4.0, r.bottom() - 1.0),
                                ],
                                egui::Stroke::new(2.0_f32, accent),
                            );
                        }
                        if resp.clicked() {
                            tab = idx;
                        }
                    };
                    tab_btn(ui, 0, t(lang, "界面", "Interface"));
                    tab_btn(ui, 1, t(lang, "编辑器", "Editor"));
                    tab_btn(ui, 2, t(lang, "会话与窗口", "Window & Session"));
                });
                ui.separator();
                ui.add_space(4.0);
                match tab {
                    0 => {
                        ui.horizontal(|ui| {
                            ui.label("Language:");
                            if ui
                                .add(egui::Button::new("简体中文").selected(eff_lang == Lang::Zh))
                                .clicked()
                            {
                                new_lang = Some(Lang::Zh);
                            }
                            if ui
                                .add(egui::Button::new("English").selected(eff_lang == Lang::En))
                                .clicked()
                            {
                                new_lang = Some(Lang::En);
                            }
                        });
                        ui.add_space(4.0);
                        ui.horizontal(|ui| {
                            ui.label(t(lang, "主题配色:", "Color theme:"));
                            egui::ComboBox::from_id_salt("dc_prefs_theme")
                                .selected_text(eff_theme_name)
                                .width(230.0)
                                .show_ui(ui, |ui| {
                                    for th in THEMES.iter() {
                                        if ui
                                            .add(egui::Button::new(th.name(lang)).selected(eff_theme_id == th.id))
                                            .clicked()
                                        {
                                            new_theme = Some(th.id.to_string());
                                        }
                                    }
                                });
                        });
                        ui.add_space(6.0);
                        ui.label(
                            RichText::new(t(
                                lang,
                                "提示：界面语言也可在「设置 → 界面语言」中切换，主题配色可在「设置 → 主题配色」中切换。",
                                "Tip: the UI language can also be switched via Settings → UI Language, and themes via Settings → Color Theme.",
                            ))
                            .size(11.5)
                            .color(muted),
                        );
                    }
                    1 => {
                        ui.horizontal(|ui| {
                            ui.label(t(lang, "字号:", "Font size:"));
                            ui.add(egui::Slider::new(&mut font_size, 8.0..=48.0).step_by(1.0).suffix(" px"));
                        });
                        ui.horizontal(|ui| {
                            ui.label(t(lang, "制表符宽度:", "Tab size:"));
                            ui.add(egui::Slider::new(&mut tab_size, 1usize..=16usize));
                            ui.checkbox(&mut use_spaces, t(lang, "用空格代替制表符", "Insert spaces instead of tabs"));
                        });
                        ui.add_space(4.0);
                        ui.checkbox(&mut word_wrap, t(lang, "自动换行", "Word wrap"));
                        ui.checkbox(&mut show_line_numbers, t(lang, "显示行号", "Show line numbers"));
                        ui.checkbox(&mut highlight_current_line, t(lang, "高亮当前行", "Highlight current line"));
                        ui.checkbox(&mut auto_indent, t(lang, "自动缩进", "Auto indent"));
                        ui.checkbox(&mut bracket_match, t(lang, "括号匹配高亮", "Brace match highlight"));
                    }
                    _ => {
                        ui.checkbox(&mut show_toolbar, t(lang, "显示工具栏", "Show toolbar"));
                        ui.checkbox(&mut show_status_bar, t(lang, "显示状态栏", "Show status bar"));
                        ui.checkbox(&mut always_on_top, t(lang, "窗口置顶", "Always on top"));
                        ui.checkbox(&mut restore_session, t(lang, "启动时恢复上次会话", "Restore previous session on startup"));
                    }
                }
                ui.add_space(10.0);
                ui.separator();
                ui.horizontal(|ui| {
                    if ui.button(t(lang, "确定", "OK")).clicked() {
                        ok = true;
                    }
                    if ui.button(t(lang, "取消", "Cancel")).clicked() {
                        cancel = true;
                    }
                });
            });
        self.prefs_tab = tab;
        self.prefs_lang = new_lang;
        self.prefs_theme = new_theme;

        if ok {
            apply = true;
            open = false;
        } else if cancel {
            open = false;
        }
        if apply {
            let font_changed = (self.settings.editor_font_size - font_size).abs() > f32::EPSILON;
            let wrap_changed = self.settings.word_wrap != word_wrap;
            let bracket_changed = self.settings.bracket_match != bracket_match;
            self.settings.editor_font_size = font_size.clamp(8.0, 48.0);
            self.settings.tab_size = tab_size.clamp(1, 16);
            self.settings.use_spaces = use_spaces;
            self.settings.word_wrap = word_wrap;
            self.settings.show_line_numbers = show_line_numbers;
            self.settings.highlight_current_line = highlight_current_line;
            self.settings.auto_indent = auto_indent;
            self.settings.bracket_match = bracket_match;
            self.settings.restore_session = restore_session;
            self.settings.always_on_top = always_on_top;
            self.settings.show_toolbar = show_toolbar;
            self.settings.show_status_bar = show_status_bar;
            if let Some(l) = self.prefs_lang {
                self.settings.lang = l;
            }
            let theme_changed = self.prefs_theme.is_some();
            if let Some(tid) = self.prefs_theme.clone() {
                self.theme = crate::theme::theme_by_id(&tid);
                self.settings.theme = self.theme.id.to_string();
            }
            if font_changed || wrap_changed || theme_changed {
                self.invalidate_all_highlight();
            }
            if bracket_changed {
                self.invalidate_active_highlight();
            }
            self.style_theme = None;
            self.save_settings();
            self.prefs_lang = None;
            self.prefs_theme = None;
        }
        if !open {
            self.show_prefs = false;
        }
    }

    fn show_fif_dialog(&mut self, ctx: &Context) {
        if !self.fif.open {
            return;
        }
        let lang = self.lang();
        let theme = self.theme;
        let mut open = true;
        let mut close_clicked = false;
        let mut do_find = false;
        let mut do_replace = false;
        let mut pick_dir = false;

        egui::Window::new(t(lang, "在文件中查找", "Find in Files"))
            .collapsible(false)
            .resizable(true)
            .default_width(780.0)
            .default_height(540.0)
            .open(&mut open)
            .show(ctx, |ui| {
                let fif = &mut self.fif;
                egui::Grid::new("dc_fif_grid")
                    .num_columns(2)
                    .spacing([8.0, 6.0])
                    .show(ui, |ui| {
                        ui.label(t(lang, "查找内容:", "Find what:"));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut fif.needle)
                                .id(egui::Id::new("dc_fif_needle"))
                                .desired_width(560.0),
                        );
                        if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                            do_find = true;
                        }
                        ui.end_row();
                        ui.label(t(lang, "替换为:", "Replace with:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut fif.replacement)
                                .id(egui::Id::new("dc_fif_repl"))
                                .desired_width(560.0),
                        );
                        ui.end_row();
                        ui.label(t(lang, "目录:", "Directory:"));
                        ui.horizontal(|ui| {
                            ui.add(
                                egui::TextEdit::singleline(&mut fif.directory)
                                    .id(egui::Id::new("dc_fif_dir"))
                                    .desired_width(440.0),
                            );
                            if ui.button(t(lang, "浏览...", "Browse...")).clicked() {
                                pick_dir = true;
                            }
                        });
                        ui.end_row();
                        ui.label(t(lang, "文件过滤:", "Filters:"));
                        ui.add(
                            egui::TextEdit::singleline(&mut fif.filter)
                                .id(egui::Id::new("dc_fif_filter"))
                                .desired_width(560.0)
                                .hint_text("*.txt;*.rs;*.py;*.md"),
                        );
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.checkbox(&mut fif.opts.match_case, t(lang, "区分大小写", "Match case"));
                    ui.checkbox(&mut fif.opts.whole_word, t(lang, "全词匹配", "Whole word"));
                    ui.checkbox(&mut fif.opts.regex, t(lang, "正则表达式", "Regular expression"));
                    ui.separator();
                    if ui.button(t(lang, "查找全部", "Find All")).clicked() {
                        do_find = true;
                    }
                    if ui.button(t(lang, "全部替换", "Replace All")).clicked() {
                        do_replace = true;
                    }
                    if ui.button(t(lang, "关闭", "Close")).clicked() {
                        close_clicked = true;
                    }
                });
                if !fif.message.is_empty() {
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new(&fif.message)
                            .size(12.0)
                            .strong()
                            .color(ThemeSpec::c(theme.accent)),
                    );
                }
                ui.add_space(4.0);
                ui.label(
                    RichText::new(t(
                        lang,
                        "结果会显示在编辑器下方的“搜索结果”面板中，点击可跳转到对应行。",
                        "Results appear in the Search Results panel below the editor; click an entry to jump to that line.",
                    ))
                    .size(11.5)
                    .color(ThemeSpec::c(theme.muted)),
                );
            });

        if pick_dir {
            let mut dialog = self.file_dialog();
            let current = self.fif.directory.trim();
            if !current.is_empty() && Path::new(current).is_dir() {
                dialog = dialog.set_directory(current);
            }
            if let Some(dir) = dialog.pick_folder() {
                self.fif.directory = dir.display().to_string();
            }
        }
        if do_replace {
            self.run_replace_in_files();
        } else if do_find {
            self.run_find_in_files();
        }
        if close_clicked {
            open = false;
        }
        self.fif.open = open;
    }
}

fn file_mtime(path: &Path) -> Option<u64> {
    let meta = fs::metadata(path).ok()?;
    let mt = meta.modified().ok()?;
    mt.duration_since(std::time::UNIX_EPOCH).ok().map(|d| d.as_nanos() as u64)
}

fn json_escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn base64_encode(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let n = ((chunk[0] as u32) << 16)
            | ((*chunk.get(1).unwrap_or(&0) as u32) << 8)
            | (*chunk.get(2).unwrap_or(&0) as u32);
        out.push(T[((n >> 18) & 63) as usize] as char);
        out.push(T[((n >> 12) & 63) as usize] as char);
        out.push(if chunk.len() > 1 { T[((n >> 6) & 63) as usize] as char } else { '=' });
        out.push(if chunk.len() > 2 { T[(n & 63) as usize] as char } else { '=' });
    }
    out
}

fn base64_val(c: u8) -> Option<u8> {
    match c {
        b'A'..=b'Z' => Some(c - b'A'),
        b'a'..=b'z' => Some(c - b'a' + 26),
        b'0'..=b'9' => Some(c - b'0' + 52),
        b'+' | b'-' => Some(62),
        b'/' | b'_' => Some(63),
        _ => None,
    }
}

fn base64_decode(s: &str) -> Option<String> {
    let mut vals: Vec<u8> = Vec::new();
    for b in s.bytes() {
        if b.is_ascii_whitespace() {
            continue;
        }
        if b == b'=' {
            break;
        }
        vals.push(base64_val(b)?);
    }
    if vals.len() % 4 == 1 {
        return None;
    }
    let mut out: Vec<u8> = Vec::new();
    for chunk in vals.chunks(4) {
        let mut n = 0u32;
        for (i, v) in chunk.iter().enumerate() {
            n |= (*v as u32) << (18 - 6 * i);
        }
        out.push(((n >> 16) & 0xff) as u8);
        if chunk.len() > 2 {
            out.push(((n >> 8) & 0xff) as u8);
        }
        if chunk.len() > 3 {
            out.push((n & 0xff) as u8);
        }
    }
    String::from_utf8(out).ok()
}

fn url_encode(s: &str) -> String {
    let mut out = String::with_capacity(s.len() * 2);
    for b in s.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

fn url_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hi = (bytes[i + 1] as char).to_digit(16);
                let lo = (bytes[i + 2] as char).to_digit(16);
                if let (Some(h), Some(l)) = (hi, lo) {
                    out.push((h * 16 + l) as u8);
                    i += 3;
                    continue;
                }
                out.push(bytes[i]);
                i += 1;
            }
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}
