//! Event-driven, bounded Spotlight search engine for SubsonicOS.
//! Searches registered apps, settings entries, system actions, and safe arithmetic expressions.
//! Zero AI, zero background full-disk crawling.

use std::fs;
use std::path::Path;

pub const MAX_RESULTS: usize = 8;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EntryKind {
    Application,
    Setting,
    Action,
    Calculator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchEntry {
    pub title: String,
    pub subtitle: String,
    pub exec: String,
    pub kind: EntryKind,
}

/// Minimal `.desktop` entry parser supporting `Name`, `Comment`, `Exec`, `NoDisplay`.
pub fn parse_desktop_entry(contents: &str) -> Option<SearchEntry> {
    let mut in_desktop_section = false;
    let mut name = None;
    let mut comment = String::new();
    let mut exec = None;
    let mut no_display = false;

    for raw in contents.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            in_desktop_section = line == "[Desktop Entry]";
            continue;
        }
        if !in_desktop_section {
            continue;
        }
        if let Some((k, v)) = line.split_once('=') {
            match k.trim() {
                "Name" if name.is_none() => name = Some(v.trim().to_string()),
                "Comment" if comment.is_empty() => comment = v.trim().to_string(),
                "Exec" if exec.is_none() => exec = Some(strip_field_codes(v.trim())),
                "NoDisplay" => no_display = v.trim().eq_ignore_ascii_case("true"),
                _ => {}
            }
        }
    }

    if no_display {
        return None;
    }

    Some(SearchEntry {
        title: name?,
        subtitle: comment,
        exec: exec?,
        kind: EntryKind::Application,
    })
}

fn strip_field_codes(exec: &str) -> String {
    exec.split_whitespace()
        .filter(|tok| !matches!(*tok, "%f" | "%F" | "%u" | "%U" | "%d" | "%D" | "%i" | "%c" | "%k"))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Scan standard `.desktop` directories once on startup (or on explicit refresh).
pub fn load_desktop_apps(dirs: &[&Path]) -> Vec<SearchEntry> {
    let mut entries = Vec::new();
    for dir in dirs {
        let Ok(read_dir) = fs::read_dir(dir) else {
            continue;
        };
        for item in read_dir.flatten() {
            let path = item.path();
            if path.extension().and_then(|s| s.to_str()) != Some("desktop") {
                continue;
            }
            if let Ok(text) = fs::read_to_string(&path) {
                if let Some(entry) = parse_desktop_entry(&text) {
                    entries.push(entry);
                }
            }
        }
    }
    entries.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
    entries
}

/// Built-in default SubsonicOS apps + system actions.
pub fn default_system_entries() -> Vec<SearchEntry> {
    vec![
        SearchEntry {
            title: "Subsonic Finder".to_string(),
            subtitle: "File Manager".to_string(),
            exec: "subsonic-finder".to_string(),
            kind: EntryKind::Application,
        },
        SearchEntry {
            title: "Subsonic Terminal".to_string(),
            subtitle: "Terminal Emulator".to_string(),
            exec: "subsonic-terminal".to_string(),
            kind: EntryKind::Application,
        },
        SearchEntry {
            title: "Subsonic Task Manager".to_string(),
            subtitle: "Processes & Memory".to_string(),
            exec: "subsonic-taskman".to_string(),
            kind: EntryKind::Application,
        },
        SearchEntry {
            title: "Subsonic Settings".to_string(),
            subtitle: "System & Appearance".to_string(),
            exec: "subsonic-settings".to_string(),
            kind: EntryKind::Application,
        },
        SearchEntry {
            title: "Lunar Browser".to_string(),
            subtitle: "Web Browser".to_string(),
            exec: "lunar-linux".to_string(),
            kind: EntryKind::Application,
        },
        SearchEntry {
            title: "Appearance & Theme".to_string(),
            subtitle: "System, Light, Dark & Liquid Glass".to_string(),
            exec: "subsonic-settings --page appearance".to_string(),
            kind: EntryKind::Setting,
        },
        SearchEntry {
            title: "Power Off".to_string(),
            subtitle: "Shut down SubsonicOS".to_string(),
            exec: "poweroff".to_string(),
            kind: EntryKind::Action,
        },
        SearchEntry {
            title: "Reboot".to_string(),
            subtitle: "Restart SubsonicOS".to_string(),
            exec: "reboot".to_string(),
            kind: EntryKind::Action,
        },
    ]
}

/// Perform bounded ranked search across `index` plus safe arithmetic evaluation.
pub fn search(index: &[SearchEntry], query: &str) -> Vec<SearchEntry> {
    let q = query.trim();
    let mut results = Vec::new();

    if q.is_empty() {
        return index.iter().take(MAX_RESULTS).cloned().collect();
    }

    if let Some(val) = eval_simple_math(q) {
        let formatted = if (val.fract()).abs() < 1e-9 {
            format!("{}", val.round() as i64)
        } else {
            format!("{val:.6}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        };
        results.push(SearchEntry {
            title: formatted,
            subtitle: format!("= {q}"),
            exec: String::new(),
            kind: EntryKind::Calculator,
        });
    }

    let q_lower = q.to_lowercase();
    let mut scored: Vec<(u8, &SearchEntry)> = index
        .iter()
        .filter_map(|e| {
            let t = e.title.to_lowercase();
            let s = e.subtitle.to_lowercase();
            if t == q_lower {
                Some((0, e))
            } else if t.starts_with(&q_lower) {
                Some((1, e))
            } else if t.contains(&q_lower) {
                Some((2, e))
            } else if s.contains(&q_lower) {
                Some((3, e))
            } else {
                None
            }
        })
        .collect();

    scored.sort_by_key(|(rank, e)| (*rank, e.title.len()));
    for (_, entry) in scored {
        if results.len() >= MAX_RESULTS {
            break;
        }
        results.push(entry.clone());
    }
    results
}

/// Safe recursive-descent arithmetic evaluator (`+`, `-`, `*`, `/`, parentheses).
pub fn eval_simple_math(expr: &str) -> Option<f64> {
    let bytes: Vec<u8> = expr.bytes().filter(|b| !b.is_ascii_whitespace()).collect();
    if bytes.is_empty() || !bytes.iter().any(|b| matches!(b, b'+' | b'-' | b'*' | b'/')) {
        return None;
    }
    let mut parser = MathParser { bytes: &bytes, pos: 0 };
    let val = parser.parse_expr()?;
    if parser.pos == parser.bytes.len() && val.is_finite() {
        Some(val)
    } else {
        None
    }
}

struct MathParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> MathParser<'a> {
    fn parse_expr(&mut self) -> Option<f64> {
        let mut val = self.parse_term()?;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'+' => {
                    self.pos += 1;
                    val += self.parse_term()?;
                }
                b'-' => {
                    self.pos += 1;
                    val -= self.parse_term()?;
                }
                _ => break,
            }
        }
        Some(val)
    }

    fn parse_term(&mut self) -> Option<f64> {
        let mut val = self.parse_factor()?;
        while self.pos < self.bytes.len() {
            match self.bytes[self.pos] {
                b'*' => {
                    self.pos += 1;
                    val *= self.parse_factor()?;
                }
                b'/' => {
                    self.pos += 1;
                    let rhs = self.parse_factor()?;
                    if rhs == 0.0 {
                        return None;
                    }
                    val /= rhs;
                }
                _ => break,
            }
        }
        Some(val)
    }

    fn parse_factor(&mut self) -> Option<f64> {
        if self.pos >= self.bytes.len() {
            return None;
        }
        if self.bytes[self.pos] == b'-' {
            self.pos += 1;
            return Some(-self.parse_factor()?);
        }
        if self.bytes[self.pos] == b'(' {
            self.pos += 1;
            let v = self.parse_expr()?;
            if self.pos >= self.bytes.len() || self.bytes[self.pos] != b')' {
                return None;
            }
            self.pos += 1;
            return Some(v);
        }
        let start = self.pos;
        while self.pos < self.bytes.len()
            && (self.bytes[self.pos].is_ascii_digit() || self.bytes[self.pos] == b'.')
        {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        let s = std::str::from_utf8(&self.bytes[start..self.pos]).ok()?;
        s.parse::<f64>().ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_desktop_and_strips_field_codes() {
        let raw = "[Desktop Entry]\nName=Lunar Browser\nComment=Fast web\nExec=lunar-linux %U\n";
        let entry = parse_desktop_entry(raw).unwrap();
        assert_eq!(entry.title, "Lunar Browser");
        assert_eq!(entry.exec, "lunar-linux");
        assert_eq!(entry.kind, EntryKind::Application);
    }

    #[test]
    fn hides_nodisplay_entries() {
        let raw = "[Desktop Entry]\nName=Hidden\nExec=true\nNoDisplay=true\n";
        assert!(parse_desktop_entry(raw).is_none());
    }

    #[test]
    fn ranked_search_and_math() {
        let idx = default_system_entries();
        let res = search(&idx, "term");
        assert_eq!(res[0].title, "Subsonic Terminal");

        let math = search(&idx, "(12 + 8) * 3");
        assert_eq!(math[0].kind, EntryKind::Calculator);
        assert_eq!(math[0].title, "60");
        assert_eq!(eval_simple_math("10 / 0"), None);
    }
}
