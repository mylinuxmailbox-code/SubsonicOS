//! Core scrollback buffer, ANSI escape stripper, shell detection, and real POSIX PTY.
//! Keeps terminal emulation logic decoupled from GTK4 for fast, portable unit tests.

pub mod pty;
pub use pty::PtySession;

use std::collections::VecDeque;
use std::env;

pub const DEFAULT_SCROLLBACK_LINES: usize = 2000;

/// Resolve the user's preferred interactive shell, falling back to `/bin/sh` (`ash` on Alpine).
pub fn default_shell() -> String {
    env::var("SHELL")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "/bin/sh".to_string())
}

/// Bounded line-based scrollback buffer to cap memory usage on low-RAM ARM64 devices.
#[derive(Debug, Clone)]
pub struct ScrollbackBuffer {
    max_lines: usize,
    lines: VecDeque<String>,
}

impl Default for ScrollbackBuffer {
    fn default() -> Self {
        Self::new(DEFAULT_SCROLLBACK_LINES)
    }
}

impl ScrollbackBuffer {
    pub fn new(max_lines: usize) -> Self {
        Self {
            max_lines: max_lines.max(1),
            lines: VecDeque::new(),
        }
    }

    pub fn push_line(&mut self, line: impl Into<String>) {
        if self.lines.len() >= self.max_lines {
            self.lines.pop_front();
        }
        self.lines.push_back(strip_ansi_csi(&line.into()));
    }

    pub fn push_chunk(&mut self, chunk: &str) {
        for line in chunk.split('\n') {
            self.push_line(line.trim_end_matches('\r'));
        }
    }

    pub fn len(&self) -> usize {
        self.lines.len()
    }

    pub fn is_empty(&self) -> bool {
        self.lines.is_empty()
    }

    pub fn clear(&mut self) {
        self.lines.clear();
    }

    pub fn as_text(&self) -> String {
        let mut out = String::new();
        for (i, line) in self.lines.iter().enumerate() {
            if i > 0 {
                out.push('\n');
            }
            out.push_str(line);
        }
        out
    }
}

/// Strip basic ANSI CSI sequences (`ESC [ ... <final>`) for clean plain-text rendering/copy.
pub fn strip_ansi_csi(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    let mut chars = input.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' && chars.peek() == Some(&'[') {
            chars.next();
            for seq_c in chars.by_ref() {
                if ('@'..='~').contains(&seq_c) {
                    break;
                }
            }
            continue;
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrollback_is_bounded_and_strips_ansi() {
        let mut buf = ScrollbackBuffer::new(3);
        buf.push_line("\x1b[32mhello\x1b[0m");
        buf.push_line("two");
        buf.push_line("three");
        buf.push_line("four");
        assert_eq!(buf.len(), 3);
        assert_eq!(buf.as_text(), "two\nthree\nfour");
        assert_eq!(strip_ansi_csi("\x1b[1;31merror\x1b[0m"), "error");
    }

    #[test]
    fn shell_resolution_never_empty() {
        assert!(!default_shell().is_empty());
    }
}
