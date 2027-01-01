//! `/proc` and `/sys` parsers for Subsonic Task Manager.
//! Never fabricates CPU/GPU metrics when the kernel driver does not expose them.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemorySnapshot {
    pub total_kb: u64,
    pub available_kb: u64,
    pub free_kb: u64,
}

impl MemorySnapshot {
    pub fn used_kb(&self) -> u64 {
        self.total_kb.saturating_sub(self.available_kb)
    }

    pub fn used_percent(&self) -> u8 {
        if self.total_kb == 0 {
            return 0;
        }
        ((self.used_kb() * 100) / self.total_kb) as u8
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessEntry {
    pub pid: u32,
    pub name: String,
    pub rss_kb: u64,
}

pub fn parse_meminfo(contents: &str) -> MemorySnapshot {
    let mut snap = MemorySnapshot {
        total_kb: 0,
        available_kb: 0,
        free_kb: 0,
    };
    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let Some(key) = parts.next() else { continue };
        let Some(val) = parts.next().and_then(|v| v.parse::<u64>().ok()) else {
            continue;
        };
        match key {
            "MemTotal:" => snap.total_kb = val,
            "MemAvailable:" => snap.available_kb = val,
            "MemFree:" => snap.free_kb = val,
            _ => {}
        }
    }
    snap
}

pub fn read_meminfo() -> Option<MemorySnapshot> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    Some(parse_meminfo(&text))
}

pub fn parse_vm_rss_kb(status_contents: &str) -> u64 {
    for line in status_contents.lines() {
        if let Some(rest) = line.strip_prefix("VmRSS:") {
            if let Some(val) = rest.split_whitespace().next().and_then(|v| v.parse().ok()) {
                return val;
            }
        }
    }
    0
}

/// Read live processes from `/proc` sorted by RSS descending (Linux only; returns empty elsewhere).
pub fn list_processes(proc_root: &Path) -> Vec<ProcessEntry> {
    let Ok(entries) = fs::read_dir(proc_root) else {
        return Vec::new();
    };
    let mut procs = Vec::new();
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        let Ok(pid) = name.parse::<u32>() else {
            continue;
        };
        let pdir = entry.path();
        let comm = fs::read_to_string(pdir.join("comm"))
            .map(|s| s.trim().to_string())
            .unwrap_or_default();
        if comm.is_empty() {
            continue;
        }
        let rss_kb = fs::read_to_string(pdir.join("status"))
            .map(|s| parse_vm_rss_kb(&s))
            .unwrap_or(0);
        procs.push(ProcessEntry {
            pid,
            name: comm,
            rss_kb,
        });
    }
    procs.sort_by(|a, b| b.rss_kb.cmp(&a.rss_kb).then_with(|| a.pid.cmp(&b.pid)));
    procs
}

/// Detect whether the DRM driver exposes a real GPU busy metric; returns `None` if unavailable.
pub fn read_gpu_busy_percent(drm_root: &Path) -> Option<u8> {
    let entries = fs::read_dir(drm_root).ok()?;
    for entry in entries.flatten() {
        let candidate = entry.path().join("device").join("gpu_busy_percent");
        if let Ok(raw) = fs::read_to_string(candidate) {
            if let Ok(pct) = raw.trim().parse::<u8>() {
                return Some(pct.min(100));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_subsonic_meminfo_fixture() {
        let fixture = "\
MemTotal:        2016832 kB
MemFree:         1927100 kB
MemAvailable:    1918592 kB
Buffers:            2228 kB
";
        let snap = parse_meminfo(fixture);
        assert_eq!(snap.total_kb, 2_016_832);
        assert_eq!(snap.used_kb(), 98_240);
        assert_eq!(snap.used_percent(), 4);
    }

    #[test]
    fn parses_vm_rss_and_honest_gpu_absence() {
        let status = "Name:\tseatd\nVmRSS:\t     560 kB\n";
        assert_eq!(parse_vm_rss_kb(status), 560);
        assert_eq!(read_gpu_busy_percent(Path::new("/nonexistent/drm")), None);
    }
}
