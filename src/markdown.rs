//! Dc-Notepad — Notepad++ "Markdown (preinstalled)" UDL-style highlighting.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::syntax::{push_marked, MatchMark};
use crate::theme::{ThemeSpec, FONT_MONO_BOLD};
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{Color32, FontFamily, FontId, Stroke};

#[derive(Clone, Copy, PartialEq, Eq)]
enum MdStyle {
    Text,
    Heading,
    Bold,
    Italic,
    BoldItalic,
    Code,
    Link,
    Url,
    Number,
    Operator,
    Comment,
}

struct Palette {
    base: Color32,
    heading: Color32,
    emph: Color32,
    code: Color32,
    link: Color32,
    number: Color32,
    operator: Color32,
    comment: Color32,
}

fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

impl Palette {
    fn for_theme(theme: &ThemeSpec) -> Self {
        if theme.dark {
            Self {
                base: theme.plain_editor_text(),
                heading: rgb(0xFFA657),
                emph: rgb(0x8FB0FF),
                code: rgb(0x7EC699),
                link: rgb(0xC792EA),
                number: rgb(0x79C0FF),
                operator: rgb(0xB0A8FF),
                comment: rgb(0x8C8C8C),
            }
        } else {
            Self {
                base: theme.plain_editor_text(),
                heading: rgb(0xFF8000),
                emph: rgb(0x000080),
                code: rgb(0x008000),
                link: rgb(0x8000FF),
                number: rgb(0x0080FF),
                operator: rgb(0x8080FF),
                comment: rgb(0x808080),
            }
        }
    }
}

type Seg = (usize, usize, MdStyle);

fn push_seg(out: &mut Vec<Seg>, s: usize, e: usize, st: MdStyle) {
    if e <= s {
        return;
    }
    if let Some(last) = out.last_mut() {
        if last.2 == st && last.1 == s {
            last.1 = e;
            return;
        }
    }
    out.push((s, e, st));
}

fn starts_url(s: &str) -> bool {
    let lower = s.get(..8).unwrap_or(s).to_ascii_lowercase();
    lower.starts_with("http://")
        || lower.starts_with("https://")
        || lower.starts_with("ftp://")
        || lower.starts_with("ftps://")
        || s.get(..7).map(|p| p.eq_ignore_ascii_case("mailto:")).unwrap_or(false)
}

fn fence_marker(trimmed: &str) -> Option<u8> {
    let b = trimmed.as_bytes().first().copied()?;
    if b != b'`' && b != b'~' {
        return None;
    }
    let n = trimmed.bytes().take_while(|c| *c == b).count();
    if n >= 3 {
        Some(b)
    } else {
        None
    }
}

fn is_closing_fence(line: &str, marker: u8) -> bool {
    let trimmed = line.trim_start_matches([' ', '\t']);
    let n = trimmed.bytes().take_while(|c| *c == marker).count();
    n >= 3 && trimmed.bytes().skip(n).all(|c| c == b' ' || c == b'\t')
}

fn heading_prefix(trimmed: &str) -> bool {
    let n = trimmed.bytes().take_while(|c| *c == b'#').count();
    if n == 0 || n > 6 {
        return false;
    }
    match trimmed.as_bytes().get(n) {
        None => true,
        Some(b' ') | Some(b'\t') => true,
        _ => false,
    }
}

fn tokenize_line(
    line: &str,
    base: usize,
    fence: &mut Option<u8>,
    in_comment: &mut bool,
    out: &mut Vec<Seg>,
) {
    if line.is_empty() {
        return;
    }
    if let Some(marker) = *fence {
        if is_closing_fence(line, marker) {
            *fence = None;
        }
        push_seg(out, base, base + line.len(), MdStyle::Code);
        return;
    }
    let mut pos = 0usize;
    if *in_comment {
        if let Some(idx) = line.find("-->") {
            pos = idx + 3;
            push_seg(out, base, base + pos, MdStyle::Comment);
            *in_comment = false;
        } else {
            push_seg(out, base, base + line.len(), MdStyle::Comment);
            return;
        }
    }
    if pos == 0 {
        let trimmed = line.trim_start_matches([' ', '\t']);
        let indent = line.len() - trimmed.len();
        if let Some(marker) = fence_marker(trimmed) {
            *fence = Some(marker);
            push_seg(out, base, base + line.len(), MdStyle::Code);
            return;
        }
        if heading_prefix(trimmed) {
            push_seg(out, base, base + line.len(), MdStyle::Heading);
            return;
        }
        let eq = trimmed.bytes().filter(|c| *c == b'=').count();
        if eq >= 3 && trimmed.bytes().all(|c| c == b'=' || c == b' ' || c == b'\t') {
            push_seg(out, base, base + line.len(), MdStyle::Heading);
            return;
        }
        let bytes = line.as_bytes();
        let mut i = indent;
        while i < line.len() && bytes[i] == b'>' {
            push_seg(out, base + i, base + i + 1, MdStyle::Operator);
            i += 1;
            if i < line.len() && bytes[i] == b' ' {
                i += 1;
            }
        }
        let rest = &line[i..];
        if rest.starts_with("- ") || rest.starts_with("* ") || rest.starts_with("+ ") {
            push_seg(out, base + i, base + i + 1, MdStyle::Operator);
            i += 2;
        }
        pos = i;
    }
    if pos < line.len() {
        parse_inline(line, pos, base, out, in_comment);
    }
}

fn style_url_or(inner: &str, base: usize, off: usize, out: &mut Vec<Seg>) {
    if inner.is_empty() {
        return;
    }
    let st = if starts_url(inner) { MdStyle::Url } else { MdStyle::Link };
    push_seg(out, base + off, base + off + inner.len(), st);
}

fn try_emphasis(line: &str, start: usize, run: usize, c: u8) -> Option<(usize, MdStyle)> {
    let max_len = run.min(3);
    for len in (1..=max_len).rev() {
        let delim: String = std::iter::repeat(c as char).take(len).collect();
        let st = match len {
            3 => MdStyle::BoldItalic,
            2 => MdStyle::Bold,
            _ => MdStyle::Italic,
        };
        let mut search = start + run;
        while search <= line.len() {
            let rel = line.get(search..)?.find(&delim)?;
            let cs = search + rel;
            let ce = cs + len;
            let after_ok = match line[ce..].chars().next() {
                None => true,
                Some(a) => !(a.is_alphanumeric() || a == '_'),
            };
            let before_ok = match line[..cs].chars().last() {
                None => false,
                Some(b) => !b.is_whitespace(),
            };
            if after_ok && before_ok {
                return Some((ce, st));
            }
            search = ce;
        }
    }
    None
}

fn parse_inline(line: &str, from: usize, base: usize, out: &mut Vec<Seg>, in_comment: &mut bool) {
    let bytes = line.as_bytes();
    let mut plain_start = from;
    let mut i = from;
    while i < line.len() {
        let ch = line[i..].chars().next().unwrap();
        let start = i;
        let mut next: Option<usize> = None;
        match ch {
            '`' => {
                let mut n = 0;
                while start + n < bytes.len() && bytes[start + n] == b'`' {
                    n += 1;
                }
                let mut search = start + n;
                let mut close_end = None;
                while let Some(rel) = line[search..].find('`') {
                    let cs = search + rel;
                    let mut cn = 0;
                    while cs + cn < bytes.len() && bytes[cs + cn] == b'`' {
                        cn += 1;
                    }
                    if cn == n {
                        close_end = Some(cs + cn);
                        break;
                    }
                    search = cs + cn;
                }
                let end = close_end.unwrap_or(start + n);
                push_seg(out, base + plain_start, base + start, MdStyle::Text);
                push_seg(out, base + start, base + end, MdStyle::Code);
                plain_start = end;
                next = Some(end);
            }
            '!' | '[' => {
                let br = if ch == '!' { i + 1 } else { i };
                if br < bytes.len() && bytes[br] == b'[' {
                    if let Some(rel) = line[br + 1..].find(']') {
                        let rbr = br + 1 + rel;
                        let mut end = rbr + 1;
                        push_seg(out, base + plain_start, base + start, MdStyle::Text);
                        push_seg(out, base + start, base + end, MdStyle::Link);
                        if end < bytes.len() && bytes[end] == b'(' {
                            if let Some(rel2) = line[end + 1..].find(')') {
                                let rp = end + 1 + rel2;
                                push_seg(out, base + end, base + end + 1, MdStyle::Link);
                                style_url_or(&line[end + 1..rp], base, end + 1, out);
                                push_seg(out, base + rp, base + rp + 1, MdStyle::Link);
                                end = rp + 1;
                            }
                        } else if end < bytes.len() && bytes[end] == b'[' {
                            if let Some(rel2) = line[end + 1..].find(']') {
                                let rb2 = end + 1 + rel2 + 1;
                                push_seg(out, base + end, base + rb2, MdStyle::Link);
                                end = rb2;
                            }
                        }
                        plain_start = end;
                        next = Some(end);
                    }
                }
            }
            '<' => {
                if line[start..].starts_with("<!--") {
                    push_seg(out, base + plain_start, base + start, MdStyle::Text);
                    if let Some(rel) = line[start + 4..].find("-->") {
                        let e = start + 4 + rel + 3;
                        push_seg(out, base + start, base + e, MdStyle::Comment);
                        plain_start = e;
                        next = Some(e);
                    } else {
                        push_seg(out, base + start, base + line.len(), MdStyle::Comment);
                        *in_comment = true;
                        plain_start = line.len();
                        next = Some(line.len());
                    }
                } else if let Some(rel) = line[start + 1..].find('>') {
                    let gt = start + 1 + rel;
                    if starts_url(&line[start + 1..gt]) {
                        push_seg(out, base + plain_start, base + start + 1, MdStyle::Text);
                        push_seg(out, base + start + 1, base + gt, MdStyle::Url);
                        plain_start = gt;
                        next = Some(gt);
                    }
                }
            }
            '*' | '_' => {
                let c = ch as u8;
                let mut n = 0;
                while start + n < bytes.len() && bytes[start + n] == c {
                    n += 1;
                }
                let left_ok = c != b'_' || start == from || {
                    let prev = line[..start].chars().last().unwrap();
                    !(prev.is_alphanumeric() || prev == '_')
                };
                if left_ok {
                    if let Some((end, st)) = try_emphasis(line, start, n, c) {
                        push_seg(out, base + plain_start, base + start, MdStyle::Text);
                        push_seg(out, base + start, base + end, st);
                        plain_start = end;
                        next = Some(end);
                    }
                }
            }
            '|' => {
                push_seg(out, base + plain_start, base + start, MdStyle::Text);
                push_seg(out, base + start, base + start + 1, MdStyle::Operator);
                plain_start = start + 1;
                next = Some(start + 1);
            }
            '0'..='9' => {
                let prev_word = start > 0 && {
                    let p = line[..start].chars().last().unwrap();
                    p.is_ascii_alphanumeric() || p == '_'
                };
                if !prev_word {
                    let mut j = start;
                    loop {
                        while j < bytes.len() && bytes[j].is_ascii_digit() {
                            j += 1;
                        }
                        if j + 1 < bytes.len() && bytes[j] == b'.' && bytes[j + 1].is_ascii_digit() {
                            j += 1;
                        } else {
                            break;
                        }
                    }
                    if j < bytes.len() && bytes[j] == b'.' && !bytes.get(j + 1).map(|b| b.is_ascii_digit()).unwrap_or(false) {
                        j += 1;
                    }
                    let after_word = line[j..].chars().next().map(|c| c.is_ascii_alphanumeric() || c == '_').unwrap_or(false);
                    if !after_word {
                        push_seg(out, base + plain_start, base + start, MdStyle::Text);
                        push_seg(out, base + start, base + j, MdStyle::Number);
                        plain_start = j;
                        next = Some(j);
                    } else {
                        next = Some(j);
                    }
                }
            }
            'h' | 'f' | 'm' if start == from || {
                let prev = line[..start].chars().last().unwrap();
                !(prev.is_ascii_alphanumeric() || prev == '_')
            } => {
                let rest = &line[start..];
                let blen = rest.bytes().take_while(|b| b.is_ascii_alphabetic() || *b == b':' || *b == b'/').count();
                if starts_url(&rest[..blen.min(rest.len())]) && rest[..blen.min(rest.len())].contains(':') {
                    let mut j = start + blen;
                    while j < line.len() {
                        let c = line[j..].chars().next().unwrap();
                        if c.is_whitespace() || matches!(c, ')' | '>' | ']' | '"' | '\'' | '<' | '（' | '）' | '，' | '。' | '；' | '、' | '｜' | '“' | '”') {
                            break;
                        }
                        j += c.len_utf8();
                    }
                    while j > start {
                        let last = line[..j].chars().last().unwrap();
                        if matches!(last, '.' | ',' | ';' | ':' | '!' | '?') {
                            j -= last.len_utf8();
                        } else {
                            break;
                        }
                    }
                    if j > start {
                        push_seg(out, base + plain_start, base + start, MdStyle::Text);
                        push_seg(out, base + start, base + j, MdStyle::Url);
                        plain_start = j;
                        next = Some(j);
                    }
                }
            }
            _ => {}
        }
        match next {
            Some(n) if n > i => i = n,
            _ => i = start + ch.len_utf8(),
        }
    }
    push_seg(out, base + plain_start, base + line.len(), MdStyle::Text);
}

fn make_format(st: MdStyle, pal: &Palette, font_id: &FontId, bold_font_id: &FontId) -> TextFormat {
    let mut f = TextFormat {
        font_id: font_id.clone(),
        color: pal.base,
        line_height: Some(crate::theme::line_height(font_id.size)),
        ..Default::default()
    };
    match st {
        MdStyle::Text => {}
        MdStyle::Heading => {
            f.font_id = bold_font_id.clone();
            f.color = pal.heading;
        }
        MdStyle::Bold => {
            f.font_id = bold_font_id.clone();
            f.color = pal.emph;
        }
        MdStyle::Italic => {
            f.color = pal.emph;
            f.italics = true;
        }
        MdStyle::BoldItalic => {
            f.font_id = bold_font_id.clone();
            f.color = pal.emph;
            f.italics = true;
        }
        MdStyle::Code => f.color = pal.code,
        MdStyle::Link => f.color = pal.link,
        MdStyle::Url => {
            f.color = pal.link;
            f.underline = Stroke::new(1.0_f32, pal.link);
        }
        MdStyle::Number => f.color = pal.number,
        MdStyle::Operator => {
            f.font_id = bold_font_id.clone();
            f.color = pal.operator;
        }
        MdStyle::Comment => {
            f.color = pal.comment;
            f.italics = true;
        }
    }
    f
}

/// Build a layout job for Markdown using Notepad++'s Markdown UDL color scheme.
pub fn layout_job(text: &str, theme: &ThemeSpec, font_size: f32, marks: &[MatchMark]) -> LayoutJob {
    let pal = Palette::for_theme(theme);
    let font_id = FontId::new(font_size, FontFamily::Monospace);
    let bold_font_id = FontId::new(font_size, FontFamily::Name(FONT_MONO_BOLD.into()));
    let mut job = LayoutJob::default();
    job.wrap.max_width = f32::INFINITY;
    job.wrap.break_anywhere = false;

    let mut segs: Vec<Seg> = Vec::new();
    let mut fence: Option<u8> = None;
    let mut in_comment = false;
    let mut offset = 0usize;
    for piece in text.split_inclusive('\n') {
        let content_len = piece.trim_end_matches(['\r', '\n']).len();
        tokenize_line(&piece[..content_len], offset, &mut fence, &mut in_comment, &mut segs);
        if content_len < piece.len() {
            push_seg(&mut segs, offset + content_len, offset + piece.len(), MdStyle::Text);
        }
        offset += piece.len();
    }

    let mut mark_cursor = 0usize;
    let mut pos = 0usize;
    for (s, e, st) in segs {
        let s = s.min(text.len());
        let e = e.min(text.len());
        if e <= pos {
            continue;
        }
        if s > pos {
            let fmt = make_format(MdStyle::Text, &pal, &font_id, &bold_font_id);
            push_marked(&mut job, &text[pos..s], pos, &fmt, marks, &mut mark_cursor);
        }
        let s = s.max(pos);
        let fmt = make_format(st, &pal, &font_id, &bold_font_id);
        push_marked(&mut job, &text[s..e], s, &fmt, marks, &mut mark_cursor);
        pos = e;
    }
    if pos < text.len() {
        let fmt = make_format(MdStyle::Text, &pal, &font_id, &bold_font_id);
        push_marked(&mut job, &text[pos..], pos, &fmt, marks, &mut mark_cursor);
    }
    job
}
