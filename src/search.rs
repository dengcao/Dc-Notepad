//! Dc-Notepad — incremental search, replace, and find-in-files engine.
//! Author: 邓振华（网名：邓草） | Website: http://d.5300.cn
//! GitHub: https://github.com/dengcao/Dc-Notepad | Gitee: https://gitee.com/dengzhenhua/Dc-Notepad

use crate::encoding::TextEncoding;
use regex::{NoExpand, Regex};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, Default)]
pub struct SearchOptions {
    pub match_case: bool,
    pub whole_word: bool,
    pub regex: bool,
    pub wrap_around: bool,
}

pub fn build_regex(needle: &str, opts: &SearchOptions) -> Result<Option<Regex>, String> {
    if needle.is_empty() {
        return Ok(None);
    }
    let body = if opts.regex {
        needle.to_string()
    } else {
        regex::escape(needle)
    };
    let body = if opts.whole_word {
        format!(r"\b(?:{})\b", body)
    } else {
        body
    };
    let mut flags = String::from("(?m");
    if !opts.match_case {
        flags.push('i');
    }
    flags.push(')');
    let pattern = format!("{}{}", flags, body);
    Regex::new(&pattern)
        .map(Some)
        .map_err(|e| format!("{}", e))
}

/// Byte ranges of all non-empty matches, sorted by position.
pub fn find_all(text: &str, needle: &str, opts: &SearchOptions) -> Result<Vec<(usize, usize)>, String> {
    let Some(re) = build_regex(needle, opts)? else {
        return Ok(Vec::new());
    };
    Ok(re
        .find_iter(text)
        .filter(|m| m.end() > m.start())
        .map(|m| (m.start(), m.end()))
        .collect())
}

/// Find the next (forward) or previous match starting from `from_byte`.
pub fn find_next(
    text: &str,
    needle: &str,
    opts: &SearchOptions,
    from_byte: usize,
    forward: bool,
) -> Result<Option<(usize, usize)>, String> {
    let hits = find_all(text, needle, opts)?;
    if hits.is_empty() {
        return Ok(None);
    }
    let from = from_byte.min(text.len());
    if forward {
        if let Some(hit) = hits.iter().find(|(s, _)| *s >= from) {
            return Ok(Some(*hit));
        }
        if opts.wrap_around {
            return Ok(hits.first().copied());
        }
    } else if let Some(hit) = hits.iter().rev().find(|(_, e)| *e <= from) {
        return Ok(Some(*hit));
    } else if opts.wrap_around {
        return Ok(hits.last().copied());
    }
    Ok(None)
}

pub fn replace_all(
    text: &str,
    needle: &str,
    replacement: &str,
    opts: &SearchOptions,
) -> Result<(String, usize), String> {
    let Some(re) = build_regex(needle, opts)? else {
        return Ok((text.to_string(), 0));
    };
    let count = re
        .find_iter(text)
        .filter(|m| m.end() > m.start())
        .count();
    if count == 0 {
        return Ok((text.to_string(), 0));
    }
    let replaced = if opts.regex {
        re.replace_all(text, replacement).into_owned()
    } else {
        re.replace_all(text, NoExpand(replacement)).into_owned()
    };
    Ok((replaced, count))
}

/// Replace only a specific byte range (used for "Replace" on one match).
pub fn replace_range(
    text: &str,
    start: usize,
    end: usize,
    needle: &str,
    replacement: &str,
    opts: &SearchOptions,
) -> Result<String, String> {
    if start > end || end > text.len() || !text.is_char_boundary(start) || !text.is_char_boundary(end) {
        return Err("invalid range".to_string());
    }
    if opts.regex {
        let Some(re) = build_regex(needle, opts)? else {
            return Ok(text.to_string());
        };
        let segment = &text[start..end];
        if let Some(caps) = re.captures(segment) {
            if let Some(m) = caps.get(0) {
                if m.start() == 0 && m.end() == segment.len() {
                    let mut out = String::with_capacity(text.len());
                    out.push_str(&text[..start]);
                    let mut expanded = String::new();
                    caps.expand(replacement, &mut expanded);
                    out.push_str(&expanded);
                    out.push_str(&text[end..]);
                    return Ok(out);
                }
            }
        }
        Ok(text.to_string())
    } else {
        let mut out = String::with_capacity(text.len() - (end - start) + replacement.len());
        out.push_str(&text[..start]);
        out.push_str(replacement);
        out.push_str(&text[end..]);
        Ok(out)
    }
}

#[derive(Clone, Debug)]
pub struct FindHit {
    pub path: PathBuf,
    pub line: usize,
    pub col: usize,
    pub line_text: String,
}

#[derive(Clone, Debug, Default)]
pub struct FindInFilesResult {
    pub hits: Vec<FindHit>,
    pub files_scanned: usize,
    pub files_matched: usize,
    pub truncated: bool,
    pub error: Option<String>,
}

const MAX_FILE_BYTES: u64 = 8 * 1024 * 1024;
const MAX_HITS: usize = 5000;

pub fn find_in_files(
    root: &Path,
    needle: &str,
    opts: &SearchOptions,
    filter: &str,
) -> FindInFilesResult {
    let mut result = FindInFilesResult::default();
    if needle.is_empty() {
        result.error = Some("empty search pattern".to_string());
        return result;
    }
    if !root.exists() {
        result.error = Some(format!("path not found: {}", root.display()));
        return result;
    }
    if let Err(e) = build_regex(needle, opts) {
        result.error = Some(e);
        return result;
    }
    let filters = parse_filters(filter);
    let mut regex_cache: Option<Regex> = None;
    walk_dir(
        root,
        root,
        needle,
        opts,
        &filters,
        &mut regex_cache,
        &mut result,
    );
    result
}

fn parse_filters(filter: &str) -> Vec<String> {
    filter
        .split(|c: char| c == ';' || c == ',' || c.is_whitespace())
        .map(|s| s.trim().to_lowercase())
        .filter(|s| !s.is_empty())
        .collect()
}

fn matches_filters(name: &str, filters: &[String]) -> bool {
    if filters.is_empty() {
        return true;
    }
    let lower = name.to_lowercase();
    for f in filters {
        let pattern = if f.contains('*') || f.contains('?') {
            f.clone()
        } else {
            format!("*{}", f)
        };
        let mut re = String::from("^");
        for ch in pattern.chars() {
            match ch {
                '*' => re.push_str(".*"),
                '?' => re.push('.'),
                c => {
                    if "\\.+()|[]{}^$".contains(c) {
                        re.push('\\');
                    }
                    re.push(c);
                }
            }
        }
        re.push('$');
        if let Ok(re) = Regex::new(&format!("(?i){}", re)) {
            if re.is_match(&lower) {
                return true;
            }
        }
    }
    false
}

fn walk_dir(
    root: &Path,
    dir: &Path,
    needle: &str,
    opts: &SearchOptions,
    filters: &[String],
    regex_cache: &mut Option<Regex>,
    result: &mut FindInFilesResult,
) {
    if result.hits.len() >= MAX_HITS {
        result.truncated = true;
        return;
    }
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(_) => return,
    };
    let mut paths: Vec<PathBuf> = entries.filter_map(|e| e.ok().map(|e| e.path())).collect();
    paths.sort();
    for path in paths {
        if result.hits.len() >= MAX_HITS {
            result.truncated = true;
            return;
        }
        let Ok(meta) = fs::metadata(&path) else {
            continue;
        };
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default();
        if meta.is_dir() {
            if name.starts_with('.') || name == "node_modules" || name == "target" {
                continue;
            }
            walk_dir(root, &path, needle, opts, filters, regex_cache, result);
        } else if meta.is_file() {
            if !matches_filters(name, filters) || meta.len() > MAX_FILE_BYTES || meta.len() == 0 {
                continue;
            }
            let Ok(bytes) = fs::read(&path) else {
                continue;
            };
            if bytes.len() > 4096 && bytes[..4096].contains(&0) {
                continue; // binary file
            }
            if bytes.contains(&0) {
                continue;
            }
            result.files_scanned += 1;
            let (raw, _) = TextEncoding::decode(&bytes);
            let text = crate::encoding::normalize_newlines(&raw);
            let mut file_had_hit = false;
            for (line_idx, line) in text.lines().enumerate() {
                if line.len() > 20_000 {
                    continue;
                }
                let hits = match regex_cache {
                    Some(re) => re
                        .find_iter(line)
                        .filter(|m| m.end() > m.start())
                        .map(|m| (m.start(), m.end()))
                        .collect::<Vec<_>>(),
                    None => match build_regex(needle, opts) {
                        Ok(Some(re)) => {
                            let found = re
                                .find_iter(line)
                                .filter(|m| m.end() > m.start())
                                .map(|m| (m.start(), m.end()))
                                .collect::<Vec<_>>();
                            *regex_cache = Some(re);
                            found
                        }
                        _ => Vec::new(),
                    },
                };
                for (start, _) in hits {
                    let col = line[..start].chars().count() + 1;
                    result.hits.push(FindHit {
                        path: path.clone(),
                        line: line_idx + 1,
                        col,
                        line_text: line.trim().chars().take(200).collect(),
                    });
                    file_had_hit = true;
                    if result.hits.len() >= MAX_HITS {
                        result.truncated = true;
                        break;
                    }
                }
                if result.truncated {
                    break;
                }
            }
            if file_had_hit {
                result.files_matched += 1;
            }
        }
    }
    let _ = root;
}

/// Replace inside every matching file under `root`. Returns (files changed, replacements).
pub fn replace_in_files(
    root: &Path,
    needle: &str,
    replacement: &str,
    opts: &SearchOptions,
    filter: &str,
) -> Result<(usize, usize), String> {
    let mut files_changed = 0usize;
    let mut replacements = 0usize;
    let filters = parse_filters(filter);
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let Ok(meta) = fs::metadata(&path) else {
                continue;
            };
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_string();
            if meta.is_dir() {
                if name.starts_with('.') || name == "node_modules" || name == "target" {
                    continue;
                }
                stack.push(path);
            } else if meta.is_file()
                && matches_filters(&name, &filters)
                && meta.len() <= MAX_FILE_BYTES
                && meta.len() > 0
            {
                let Ok(bytes) = fs::read(&path) else {
                    continue;
                };
                if bytes.contains(&0) {
                    continue;
                }
                let (raw, enc) = TextEncoding::decode(&bytes);
                let eol = crate::encoding::detect_line_ending(&raw)
                    .unwrap_or_else(crate::encoding::LineEnding::default_for_os);
                let normalized = crate::encoding::normalize_newlines(&raw);
                let (replaced, count) = replace_all(&normalized, needle, replacement, opts)?;
                if count > 0 {
                    let with_eol = crate::encoding::apply_line_ending(&replaced, eol);
                    let (out_bytes, _) = enc.encode(&with_eol);
                    fs::write(&path, out_bytes).map_err(|e| e.to_string())?;
                    files_changed += 1;
                    replacements += count;
                }
            }
        }
    }
    Ok((files_changed, replacements))
}
