use crate::theme::{AppearanceMode, DockPosition};
use std::fmt;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

#[derive(Debug)]
pub enum ConfigError {
    Io(io::Error),
    InvalidLine(usize, String),
    InvalidValue(String, String),
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ConfigError::Io(e) => write!(f, "I/O error: {e}"),
            ConfigError::InvalidLine(n, line) => write!(f, "invalid config line {n}: {line}"),
            ConfigError::InvalidValue(k, v) => write!(f, "invalid value for {k}: {v}"),
        }
    }
}

impl std::error::Error for ConfigError {}

impl From<io::Error> for ConfigError {
    fn from(err: io::Error) -> Self {
        ConfigError::Io(err)
    }
}

/// Persistent SubsonicOS desktop configuration stored as simple `key=value` text.
/// Avoids pulling in serde/toml/json for the base foundation crate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubsonicConfig {
    pub appearance: AppearanceMode,
    pub dock_position: DockPosition,
    pub dock_auto_hide: bool,
    pub dock_icon_size: u16,
    pub reduced_motion: bool,
    pub accent_hex: String,
    pub hostname: String,
}

impl Default for SubsonicConfig {
    fn default() -> Self {
        Self {
            appearance: AppearanceMode::System,
            dock_position: DockPosition::Bottom,
            dock_auto_hide: false,
            dock_icon_size: 44,
            reduced_motion: false,
            accent_hex: "#4C8EFF".to_string(),
            hostname: "subsonic".to_string(),
        }
    }
}

impl SubsonicConfig {
    pub fn to_kv_string(&self) -> String {
        format!(
            "appearance={}\n\
dock_position={}\n\
dock_auto_hide={}\n\
dock_icon_size={}\n\
reduced_motion={}\n\
accent_hex={}\n\
hostname={}\n",
            self.appearance.as_str(),
            self.dock_position.as_str(),
            self.dock_auto_hide,
            self.dock_icon_size,
            self.reduced_motion,
            self.accent_hex,
            self.hostname
        )
    }

    pub fn parse_kv(input: &str) -> Result<Self, ConfigError> {
        let mut cfg = Self::default();
        for (idx, raw_line) in input.lines().enumerate() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, val)) = line.split_once('=') else {
                return Err(ConfigError::InvalidLine(idx + 1, line.to_string()));
            };
            let key = key.trim();
            let val = val.trim();
            match key {
                "appearance" => {
                    cfg.appearance = AppearanceMode::parse(val)
                        .ok_or_else(|| ConfigError::InvalidValue(key.to_string(), val.to_string()))?;
                }
                "dock_position" => {
                    cfg.dock_position = DockPosition::parse(val)
                        .ok_or_else(|| ConfigError::InvalidValue(key.to_string(), val.to_string()))?;
                }
                "dock_auto_hide" => {
                    cfg.dock_auto_hide = parse_bool(key, val)?;
                }
                "dock_icon_size" => {
                    let size: u16 = val
                        .parse()
                        .map_err(|_| ConfigError::InvalidValue(key.to_string(), val.to_string()))?;
                    if !(28..=72).contains(&size) {
                        return Err(ConfigError::InvalidValue(key.to_string(), val.to_string()));
                    }
                    cfg.dock_icon_size = size;
                }
                "reduced_motion" => {
                    cfg.reduced_motion = parse_bool(key, val)?;
                }
                "accent_hex" => {
                    if !is_valid_hex_color(val) {
                        return Err(ConfigError::InvalidValue(key.to_string(), val.to_string()));
                    }
                    cfg.accent_hex = val.to_string();
                }
                "hostname" => {
                    if val.is_empty() || val.contains('\n') || val.contains(' ') {
                        return Err(ConfigError::InvalidValue(key.to_string(), val.to_string()));
                    }
                    cfg.hostname = val.to_string();
                }
                // Ignore unknown keys for forward compatibility.
                _ => {}
            }
        }
        Ok(cfg)
    }

    pub fn load_from(path: &Path) -> Result<Self, ConfigError> {
        let data = fs::read_to_string(path)?;
        Self::parse_kv(&data)
    }

    pub fn save_to(&self, path: &Path) -> Result<(), ConfigError> {
        atomic_write(path, self.to_kv_string().as_bytes())
    }
}

fn parse_bool(key: &str, val: &str) -> Result<bool, ConfigError> {
    match val {
        "true" | "1" | "yes" => Ok(true),
        "false" | "0" | "no" => Ok(false),
        _ => Err(ConfigError::InvalidValue(key.to_string(), val.to_string())),
    }
}

fn is_valid_hex_color(val: &str) -> bool {
    let bytes = val.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

/// Write `data` atomically by writing a sibling temp file, fsyncing, and renaming.
pub fn atomic_write(path: &Path, data: &[u8]) -> Result<(), ConfigError> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)?;
        }
    }
    let tmp_path = temp_sibling(path);
    let mut file = File::create(&tmp_path)?;
    file.write_all(data)?;
    file.sync_all()?;
    drop(file);
    fs::rename(&tmp_path, path)?;
    Ok(())
}

fn temp_sibling(path: &Path) -> PathBuf {
    let mut name = path
        .file_name()
        .map(|s| s.to_os_string())
        .unwrap_or_default();
    name.push(".tmp");
    path.with_file_name(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_config() {
        let cfg = SubsonicConfig {
            appearance: AppearanceMode::Dark,
            dock_position: DockPosition::Left,
            dock_auto_hide: true,
            dock_icon_size: 48,
            reduced_motion: true,
            accent_hex: "#2E7CF6".to_string(),
            hostname: "subsonic-qemu".to_string(),
        };
        let parsed = SubsonicConfig::parse_kv(&cfg.to_kv_string()).expect("parse");
        assert_eq!(parsed, cfg);
    }

    #[test]
    fn ignores_comments_and_unknown_keys() {
        let raw = "# SubsonicOS config\nfuture_flag=123\nappearance=light\n";
        let parsed = SubsonicConfig::parse_kv(raw).expect("parse");
        assert_eq!(parsed.appearance, AppearanceMode::Light);
        assert_eq!(parsed.dock_icon_size, 44);
    }

    #[test]
    fn rejects_invalid_hex_and_dock_size() {
        assert!(SubsonicConfig::parse_kv("accent_hex=blue\n").is_err());
        assert!(SubsonicConfig::parse_kv("dock_icon_size=999\n").is_err());
    }
}
