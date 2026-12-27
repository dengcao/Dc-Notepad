//! Dc-Notepad — editor surface: syntax layout, gutter, current line, smart indent.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::app::DcNotepad;
use crate::document::Document;
use crate::theme::ThemeSpec;
use eframe::egui::{
    self, Context, FontFamily, FontId, Galley, Id, Key, Modifiers, Pos2, Rect, Sense,
};
use std::sync::Arc;

struct EditorMetrics {
    galley: Arc<Galley>,
    galley_pos: Pos2,
    cursor: Option<(usize, usize)>,
    changed: bool,
    bg_clicked: bool,
}

impl DcNotepad {
    pub fn show_editor_panel(&mut self, ctx: &Context, ui: &mut egui::Ui, now: f64) {
        if self.docs.is_empty() {
            return;
        }
        let idx = self.active.min(self.docs.len() - 1);
        let theme = self.theme;
        let font_size = self.settings.editor_font_size;
        let wrap = self.settings.word_wrap;
        let show_ln = self.settings.show_line_numbers;
        let highlight_line = self.settings.highlight_current_line;
        let show_all_chars = self.settings.show_all_chars;
        let indent_guide = self.settings.indent_guide;
        let tab_size = self.settings.tab_size.clamp(1, 16);
        let eol = self.docs[idx].eol;
        let marks = {
            let d = &self.docs[idx];
            self.build_match_marks(d)
        };
        let doc_id = self.docs[idx].id;
        let editor_id = Id::new(("dc_editor", doc_id));

        self.handle_editor_keys(ctx, idx, now, editor_id);

        // Apply a queued selection/caret (go-to-line, search hit, undo, line ops).
        let pending = self.docs[idx].pending_selection.take();
        if let Some((primary, secondary)) = pending {
            let doc = &mut self.docs[idx];
            let maxc = doc.char_len();
            let p = primary.min(maxc);
            let s = secondary.min(maxc);
            let mut state = egui::widgets::text_edit::TextEditState::load(ctx, editor_id).unwrap_or_default();
            let range = if p == s {
                egui::text::CCursorRange::one(egui::text::CCursor::new(p))
            } else {
                egui::text::CCursorRange {
                    primary: egui::text::CCursor::new(p),
                    secondary: egui::text::CCursor::new(s),
                }
            };
            state.cursor.set_char_range(Some(range));
            state.store(ctx, editor_id);
            ctx.memory_mut(|m| m.request_focus(editor_id));
            doc.cursor_char = p;
            doc.sel_anchor = s;
            doc.update_cursor_metrics();
        }

        let scroll_offset = {
            let doc = &mut self.docs[idx];
            doc.pending_scroll_line
                .take()
                .map(|line0| ((line0 as f32) * crate::theme::line_height(font_size) - 48.0).max(0.0))
        };
        let line_count = self.docs[idx].line_count();
        let digits = line_count.max(1).to_string().len().max(2);
        let gutter_w = if show_ln {
            (digits as f32 * font_size * 0.64 + 46.0).max(64.0)
        } else {
            0.0
        };

        let syntax = &self.syntax;
        let doc = &mut self.docs[idx];
        if doc.highlight_cache.is_none() {
            let plain_only = doc.text.len() > 512 * 1024;
            let job = syntax.layout_job(
                &doc.text,
                &doc.syntax,
                &theme,
                font_size,
                &marks,
                f32::INFINITY,
                plain_only,
            );
            doc.highlight_cache = Some(job);
        }

        let avail_h = ui.available_height();
        let avail_w = ui.available_width();
        ui.allocate_ui_with_layout(
            egui::vec2(avail_w, avail_h),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                let result = ui.horizontal_top(|ui| {
                    ui.spacing_mut().item_spacing.x = 0.0;
                    ui.set_min_height(avail_h);
                    if show_ln {
                        ui.add_space(gutter_w);
                    }
                    // Width the text may occupy. Uses the panel-level width because
                    // both the scroll area and its parent grow to fit oversized
                    // text, which would feed back into the wrap width.
                    let wrap_w =
                        (avail_w - if show_ln { gutter_w } else { 0.0 } - 24.0).max(64.0);
                    let mut scroll = if wrap {
                        // Wrapping needs the viewport width; a horizontal scroll
                        // area would keep the content widened by unwrapped text
                        // and starve the layouter of a wrap width.
                        egui::ScrollArea::vertical()
                    } else {
                        egui::ScrollArea::both()
                    }
                    .id_salt(("dc_editor_scroll", doc_id))
                    .auto_shrink([false, false]);
                    if let Some(off) = scroll_offset {
                        scroll = scroll.vertical_scroll_offset(off);
                    }
                    let out = scroll.show(ui, |ui| {
                        let desired = if wrap { wrap_w } else { f32::INFINITY };
                        let Document {
                            text,
                            highlight_cache,
                            ..
                        } = &mut *doc;
                        let mut layouter = |ui: &egui::Ui,
                                            text: &str,
                                            _wrap_width: f32|
                         -> Arc<Galley> {
                            // The cached job may lag one frame behind the buffer (it is
                            // invalidated after edits). Reusing it would clamp the caret
                            // and paint stale glyphs, so fall back to a plain layout.
                            let mut job = match highlight_cache.as_ref() {
                                Some(cache) if cache.text == text => cache.clone(),
                                _ => {
                                    let mut job = egui::text::LayoutJob::default();
                                    job.append(
                                        text,
                                        0.0,
                                        egui::text::TextFormat {
                                            font_id: FontId::new(font_size, FontFamily::Monospace),
                                            color: ThemeSpec::c(theme.text),
                                            line_height: Some(crate::theme::line_height(font_size)),
                                            ..Default::default()
                                        },
                                    );
                                    job
                                }
                            };
                            job.wrap.max_width = if wrap {
                                wrap_w
                            } else {
                                f32::INFINITY
                            };
                            // Notepad++ wraps inside long words as well; without
                            // this a wall of text without spaces overflows and
                            // its continuation rows come out blank.
                            job.wrap.break_anywhere = wrap;
                            ui.fonts(|f| f.layout_job(job))
                        };
                        let hl_idx = if highlight_line {
                            Some(ui.painter().add(egui::Shape::Noop))
                        } else {
                            None
                        };
                        let output = egui::TextEdit::multiline(text)
                            .id(editor_id)
                            .frame(false)
                            .margin(egui::Margin::symmetric(12, 8))
                            .font(FontId::new(font_size, FontFamily::Monospace))
                            .desired_width(desired)
                            .desired_rows(1)
                            .lock_focus(true)
                            .layouter(&mut layouter)
                            .show(ui);
                        let cursor = output
                            .cursor_range
                            .map(|r| (r.primary.ccursor.index, r.secondary.ccursor.index));
                        if let Some(idx) = hl_idx {
                            let galley = &output.galley;
                            let cursor_char = cursor.map(|(p, _)| p);
                            let mut pos = 0usize;
                            let mut logical = 0usize;
                            let mut cursor_line = 0usize;
                            for row in &galley.rows {
                                let row_end = pos + row.glyphs.len();
                                if let Some(c) = cursor_char {
                                    if c >= pos && c <= row_end {
                                        cursor_line = logical;
                                    }
                                }
                                pos = row_end + usize::from(row.ends_with_newline);
                                if row.ends_with_newline {
                                    logical += 1;
                                }
                            }
                            let clip = ui.clip_rect();
                            let fill = ThemeSpec::c(theme.line_highlight);
                            logical = 0;
                            let mut first = true;
                            for row in &galley.rows {
                                if logical == cursor_line {
                                    let top = output.galley_pos.y + row.rect.top();
                                    let bottom = output.galley_pos.y + row.rect.bottom();
                                    let r = Rect::from_min_max(
                                        Pos2::new(clip.left(), top),
                                        Pos2::new(clip.right(), bottom),
                                    );
                                    if first {
                                        ui.painter().set(idx, egui::Shape::rect_filled(r, 0.0, fill));
                                        first = false;
                                    } else {
                                        ui.painter().rect_filled(r, 0.0, fill);
                                    }
                                }
                                if row.ends_with_newline {
                                    logical += 1;
                                }
                            }
                        }
                        let view = ui.clip_rect();
                        let text_bottom = output.response.rect.bottom().max(output.galley.size().y + output.galley_pos.y);
                        let mut bg_clicked = false;
                        if view.bottom() > text_bottom + 1.0 {
                            let bg_rect = Rect::from_min_max(
                                Pos2::new(view.left(), text_bottom),
                                Pos2::new(view.right(), view.bottom()),
                            );
                            let bg_resp = ui.interact(
                                bg_rect,
                                Id::new(("dc_editor_bg", doc_id)),
                                Sense::click(),
                            );
                            if bg_resp.clicked() {
                                bg_clicked = true;
                            }
                        }
                        EditorMetrics {
                            galley: output.galley.clone(),
                            galley_pos: output.galley_pos,
                            cursor,
                            changed: output.response.changed(),
                            bg_clicked,
                        }
                    });
                    (out.state.offset, out.inner_rect, out.inner)
                });

                let (offset, inner_rect, metrics) = result.inner;

                if metrics.bg_clicked {
                    let len = doc.char_len();
                    doc.pending_selection = Some((len, len));
                    doc.cursor_char = len;
                    doc.sel_anchor = len;
                    doc.update_cursor_metrics();
                }

                if indent_guide && !doc.text.is_empty() {
                    let color = ThemeSpec::c(theme.border).gamma_multiply(0.75);
                    paint_indent_guides(
                        ui,
                        inner_rect,
                        &metrics.galley,
                        metrics.galley_pos,
                        &doc.text,
                        font_size,
                        tab_size,
                        color,
                    );
                }
                if show_all_chars && !doc.text.is_empty() {
                    paint_whitespace_marks(
                        ui,
                        inner_rect,
                        &metrics.galley,
                        metrics.galley_pos,
                        font_size,
                        eol,
                    );
                }

                // Gutter (line numbers + bookmark marks), pinned while scrolling horizontally.
                if show_ln {
                    let gutter_rect = Rect::from_min_max(
                        Pos2::new(inner_rect.left() - gutter_w, inner_rect.top()),
                        Pos2::new(inner_rect.left(), inner_rect.bottom()),
                    );
                    let gp = ui.painter_at(gutter_rect);
                    gp.rect_filled(gutter_rect, 0.0, ThemeSpec::c(theme.gutter_bg));
                    if theme.id == "classic" {
                        let x = gutter_rect.left() + 2.5;
                        gp.line_segment(
                            [Pos2::new(x, gutter_rect.top()), Pos2::new(x, gutter_rect.bottom())],
                            egui::Stroke::new(1.0_f32, ThemeSpec::c(0x696969)),
                        );
                    }
                    let num_font = FontId::new(font_size, FontFamily::Monospace);
                    let cursor_line0 = doc.cursor_line.saturating_sub(1);
                    let mut line_no = 0usize;
                    let mut first_segment = true;
                    for row in &metrics.galley.rows {
                        let top = metrics.galley_pos.y + row.rect.top();
                        let bottom = top + row.rect.height();
                        let row_center = (top + bottom) * 0.5;
                        if bottom >= inner_rect.top() && top <= inner_rect.bottom() {
                            let color = if line_no == cursor_line0 {
                                ThemeSpec::c(theme.gutter_active)
                            } else {
                                ThemeSpec::c(theme.gutter_fg)
                            };
                            if doc.bookmarks.contains(&line_no) {
                                gp.circle_filled(
                                    Pos2::new(gutter_rect.left() + 11.0, row_center),
                                    4.2,
                                    ThemeSpec::c(theme.bookmark),
                                );
                            }
                            if first_segment {
                                gp.text(
                                    Pos2::new(gutter_rect.right() - 10.0, row_center),
                                    egui::Align2::RIGHT_CENTER,
                                    format!("{}", line_no + 1),
                                    num_font.clone(),
                                    color,
                                );
                            }
                        }
                        first_segment = row.ends_with_newline;
                        if row.ends_with_newline {
                            line_no += 1;
                        }
                    }
                    if metrics.galley.rows.is_empty() {
                        gp.text(
                            Pos2::new(gutter_rect.right() - 10.0, gutter_rect.top() + font_size * 1.1),
                            egui::Align2::RIGHT_CENTER,
                            "1",
                            num_font.clone(),
                            ThemeSpec::c(theme.gutter_active),
                        );
                    }
                    let resp = ui.interact(
                        gutter_rect,
                        Id::new(("dc_gutter_hit", doc_id)),
                        Sense::click(),
                    );
                    if resp.clicked() {
                        if let Some(pos) = resp.interact_pointer_pos() {
                            let mut target: Option<usize> = None;
                            let mut line_no = 0usize;
                            for row in &metrics.galley.rows {
                                let top = metrics.galley_pos.y + row.rect.top();
                                let bottom = top + row.rect.height();
                                if pos.y >= top && pos.y < bottom {
                                    target = Some(line_no);
                                    break;
                                }
                                if row.ends_with_newline {
                                    line_no += 1;
                                }
                            }
                            if let Some(line) = target.or_else(|| {
                                if metrics.galley.rows.is_empty() { Some(0) } else { None }
                            }) {
                                if !doc.bookmarks.remove(&line) {
                                    doc.bookmarks.insert(line);
                                }
                            }
                        }
                    }
                    let _ = &offset;
                }

                // Sync caret and edit state.
                if let Some((primary, secondary)) = metrics.cursor {
                    if primary != doc.cursor_char || secondary != doc.sel_anchor {
                        let old_pair = doc.matching_bracket(doc.cursor_char);
                        let new_pair = doc.matching_bracket(primary);
                        doc.cursor_char = primary;
                        doc.sel_anchor = secondary;
                        if old_pair != new_pair {
                            doc.invalidate_highlight();
                        }
                    }
                    doc.update_cursor_metrics();
                }
                if metrics.changed {
                    doc.note_user_edit(now);
                }
            },
        );

        if let Some(doc) = self.docs.get(idx) {
            if doc.highlight_cache.is_none() {
                self.current_match = None;
            }
        }
    }
}

impl DcNotepad {
    fn indent_unit(&self) -> String {
        let size = self.settings.tab_size.clamp(1, 16);
        if self.settings.use_spaces {
            " ".repeat(size)
        } else {
            "\t".to_string()
        }
    }

    fn handle_editor_keys(&mut self, ctx: &Context, idx: usize, _now: f64, editor_id: Id) {
        if !ctx.memory(|m| m.has_focus(editor_id)) {
            return;
        }
        let tab = ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Tab));
        let back_tab = if tab {
            false
        } else {
            ctx.input_mut(|i| i.consume_key(Modifiers::SHIFT, Key::Tab))
        };
        if tab {
            if self.docs.get(idx).map(|d| !d.read_only).unwrap_or(false) {
                self.apply_indent(idx, false);
            }
            return;
        }
        if back_tab {
            if self.docs.get(idx).map(|d| !d.read_only).unwrap_or(false) {
                self.apply_indent(idx, true);
            }
            return;
        }
        if self.settings.auto_indent {
            let enter = ctx.input_mut(|i| {
                i.consume_key(Modifiers::NONE, Key::Enter)
                    || i.consume_key(Modifiers::SHIFT, Key::Enter)
            });
            if enter {
                self.insert_smart_newline(idx);
            }
        }
    }

    fn insert_smart_newline(&mut self, idx: usize) {
        let unit = self.indent_unit();
        let Some(doc) = self.docs.get_mut(idx) else {
            return;
        };
        if doc.read_only {
            return;
        }
        let line = doc.cursor_line.saturating_sub(1);
        let (start_byte, _, _) = doc.line_byte_bounds(line);
        let caret_byte = doc.char_to_byte(doc.cursor_char);
        let before = if caret_byte >= start_byte && caret_byte <= doc.text.len() && doc.text.is_char_boundary(caret_byte) {
            &doc.text[start_byte..caret_byte]
        } else {
            ""
        };
        let ws: String = before.chars().take_while(|c| *c == ' ' || *c == '\t').collect();
        let trimmed = before.trim_end();
        let extra = if trimmed.ends_with('{')
            || trimmed.ends_with('(')
            || trimmed.ends_with('[')
            || trimmed.ends_with(':')
        {
            unit.as_str()
        } else {
            ""
        };
        let insert = format!("\n{}{}", ws, extra);
        doc.insert_text(&insert);
    }

    fn apply_indent(&mut self, idx: usize, unindent: bool) {
        let unit = self.indent_unit();
        let tab_size = self.settings.tab_size.clamp(1, 16);
        let use_spaces = self.settings.use_spaces;
        let Some(doc) = self.docs.get_mut(idx) else {
            return;
        };
        if doc.read_only {
            return;
        }
        let (a, b) = doc.selected_char_range();
        let anchor_is_before = doc.cursor_char >= doc.sel_anchor;
        // Plain Tab on a caret / single-line selection inserts an indent at the caret.
        if !unindent && !doc.selected_text().contains('\n') {
            if a == b {
                let text = if use_spaces {
                    let col = doc.cursor_col.saturating_sub(1);
                    let n = tab_size - (col % tab_size);
                    " ".repeat(n)
                } else {
                    unit.clone()
                };
                doc.insert_text(&text);
            } else {
                doc.insert_text(&unit);
            }
            return;
        }
        let (first, last) = doc.selected_line_range();
        let lines_n = doc.line_count();
        let first = first.min(lines_n.saturating_sub(1));
        let last = last.min(lines_n.saturating_sub(1)).max(first);
        let first_start_old = doc.line_start_char(first);
        let last_start_old = doc.line_start_char(last);
        let mut lines: Vec<String> = doc.text.split('\n').map(|s| s.to_string()).collect();
        let mut delta_first: i64 = 0;
        let mut delta_last: i64 = 0;
        for i in first..=last {
            if i >= lines.len() {
                break;
            }
            if unindent {
                let line = &lines[i];
                let rm = if line.starts_with('\t') {
                    1
                } else {
                    line.chars().take_while(|c| *c == ' ').take(tab_size).count()
                };
                if rm > 0 {
                    lines[i] = line[rm..].to_string();
                    if i == first {
                        delta_first = -(rm as i64);
                    }
                    if i == last {
                        delta_last = -(rm as i64);
                    }
                }
            } else {
                lines[i] = format!("{}{}", unit, lines[i]);
                let d = unit.chars().count() as i64;
                if i == first {
                    delta_first = d;
                }
                if i == last {
                    delta_last = d;
                }
            }
        }
        let new_text = lines.join("\n");
        let first_new_start = line_start_chars(&new_text, first);
        let last_new_start = line_start_chars(&new_text, last);
        let map_a = |old: usize| -> usize {
            if old <= first_start_old {
                first_new_start
            } else {
                let rel = (old - first_start_old) as i64 + delta_first;
                first_new_start + rel.max(0) as usize
            }
        };
        let map_b = |old: usize| -> usize {
            if old <= last_start_old {
                last_new_start
            } else {
                let rel = (old - last_start_old) as i64 + delta_last;
                last_new_start + rel.max(0) as usize
            }
        };
        let new_a = map_a(a).min(new_text.chars().count());
        let new_b = if first == last { map_a(b).min(new_text.chars().count()) } else { map_b(b).min(new_text.chars().count()) };
        let (primary, secondary) = if anchor_is_before { (new_b, new_a) } else { (new_a, new_b) };
        doc.replace_text(new_text, primary, Some(secondary));
    }
}

fn paint_indent_guides(
    ui: &egui::Ui,
    inner_rect: Rect,
    galley: &Galley,
    galley_pos: Pos2,
    text: &str,
    font_size: f32,
    tab_size: usize,
    color: egui::Color32,
) {
    let font = FontId::new(font_size, FontFamily::Monospace);
    let tw = ui.fonts(|f| f.glyph_width(&font, ' '));
    if tw <= 0.0 {
        return;
    }
    let tab_w = tw * tab_size.max(1) as f32;
    let left = galley_pos.x + 12.0;
    let mut spans: Vec<(f32, f32)> = Vec::new();
    let mut cur: Option<(f32, f32)> = None;
    for row in &galley.rows {
        let top = galley_pos.y + row.rect.top();
        let bottom = galley_pos.y + row.rect.bottom();
        cur = Some(match cur {
            Some((t, _)) => (t, bottom),
            None => (top, bottom),
        });
        if row.ends_with_newline {
            if let Some(s) = cur.take() {
                spans.push(s);
            }
        }
    }
    if let Some(s) = cur {
        spans.push(s);
    }
    let painter = ui.painter_at(inner_rect);
    let stroke = egui::Stroke::new(1.0_f32, color);
    for (line, (top, bottom)) in text.split('\n').zip(spans.iter()) {
        if *bottom < inner_rect.top() || *top > inner_rect.bottom() {
            continue;
        }
        let mut cols = 0usize;
        for ch in line.chars() {
            match ch {
                ' ' => cols += 1,
                '\t' => cols += tab_size - (cols % tab_size),
                _ => break,
            }
        }
        let levels = cols / tab_size;
        if levels == 0 {
            continue;
        }
        let y0 = top.max(inner_rect.top());
        let y1 = bottom.min(inner_rect.bottom());
        if y1 <= y0 {
            continue;
        }
        for lvl in 1..=levels {
            let x = left + lvl as f32 * tab_w - 0.5;
            painter.line_segment([Pos2::new(x, y0), Pos2::new(x, y1)], stroke);
        }
    }
}

fn paint_whitespace_marks(
    ui: &egui::Ui,
    inner_rect: Rect,
    galley: &Galley,
    galley_pos: Pos2,
    font_size: f32,
    eol: crate::encoding::LineEnding,
) {
    let painter = ui.painter_at(inner_rect);
    let orange = egui::Color32::from_rgb(0xFF, 0x8C, 0x00);
    let eol_label = match eol {
        crate::encoding::LineEnding::Crlf => "CRLF",
        crate::encoding::LineEnding::Lf => "LF",
        crate::encoding::LineEnding::Cr => "CR",
    };
    let eol_font = FontId::new((font_size * 0.62).max(8.0), FontFamily::Monospace);
    let eol_color = egui::Color32::from_rgb(0x80, 0x80, 0x80);
    let dot_r = (font_size * 0.07).max(1.0);
    for row in &galley.rows {
        let top = galley_pos.y + row.rect.top();
        let bottom = galley_pos.y + row.rect.bottom();
        if bottom < inner_rect.top() - 4.0 || top > inner_rect.bottom() + 4.0 {
            continue;
        }
        let cy = galley_pos.y + row.rect.center().y;
        for g in &row.glyphs {
            let gx = galley_pos.x + g.pos.x;
            if gx < inner_rect.left() - 24.0 || gx > inner_rect.right() + 24.0 {
                continue;
            }
            if g.chr == ' ' {
                painter.circle_filled(
                    Pos2::new(gx + g.advance_width * 0.5, cy),
                    dot_r,
                    orange,
                );
            } else if g.chr == '\t' {
                let w = g.advance_width.max(font_size * 0.5);
                let stroke = egui::Stroke::new(1.0_f32, orange);
                painter.line_segment(
                    [Pos2::new(gx + 1.0, cy), Pos2::new(gx + w - 2.0, cy)],
                    stroke,
                );
                if w > 7.0 {
                    painter.line_segment(
                        [Pos2::new(gx + w - 5.0, cy - 2.5), Pos2::new(gx + w - 2.0, cy)],
                        stroke,
                    );
                    painter.line_segment(
                        [Pos2::new(gx + w - 5.0, cy + 2.5), Pos2::new(gx + w - 2.0, cy)],
                        stroke,
                    );
                }
            }
        }
        if row.ends_with_newline {
            let x = galley_pos.x + row.rect.right() + 4.0;
            if x < inner_rect.right() + 30.0 {
                painter.text(
                    Pos2::new(x, cy),
                    egui::Align2::LEFT_CENTER,
                    eol_label,
                    eol_font.clone(),
                    eol_color,
                );
            }
        }
    }
}

fn line_start_chars(text: &str, line_idx0: usize) -> usize {
    if line_idx0 == 0 {
        return 0;
    }
    let mut seen = 0usize;
    for (i, b) in text.bytes().enumerate() {
        if b == b'\n' {
            seen += 1;
            if seen == line_idx0 {
                return text[..=i].chars().count();
            }
        }
    }
    text.chars().count()
}
