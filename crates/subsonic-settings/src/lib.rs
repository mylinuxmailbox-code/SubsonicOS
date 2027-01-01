//! Settings persistence & IPC reload orchestration for Subsonic Settings.
//! Every setting maps to real `SubsonicConfig` state persisted atomically to disk.

use std::path::Path;
use subsonic_core::{AppearanceMode, ConfigError, DockPosition, SubsonicConfig};
use subsonic_ipc::{send_command, IpcCommand};

pub fn apply_appearance(config: &mut SubsonicConfig, mode: AppearanceMode) {
    config.appearance = mode;
}

pub fn apply_dock(config: &mut SubsonicConfig, position: DockPosition, auto_hide: bool) {
    config.dock_position = position;
    config.dock_auto_hide = auto_hide;
}

pub fn save_and_notify(
    config: &SubsonicConfig,
    config_path: &Path,
    socket_path: &Path,
) -> Result<bool, ConfigError> {
    config.save_to(config_path)?;
    // Best-effort IPC notify: shell may not be running in headless/test mode.
    let notified = send_command(socket_path, &IpcCommand::ReloadTheme).is_ok();
    Ok(notified)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_real_config_atomically() {
        let dir = std::env::temp_dir().join(format!("subsonic-settings-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let cfg_path = dir.join("config.kv");
        let sock_path = dir.join("missing.sock");

        let mut cfg = SubsonicConfig::default();
        apply_appearance(&mut cfg, AppearanceMode::Dark);
        apply_dock(&mut cfg, DockPosition::Left, true);

        let notified = save_and_notify(&cfg, &cfg_path, &sock_path).expect("save");
        assert!(!notified);

        let loaded = SubsonicConfig::load_from(&cfg_path).expect("reload");
        assert_eq!(loaded.appearance, AppearanceMode::Dark);
        assert_eq!(loaded.dock_position, DockPosition::Left);
        assert!(loaded.dock_auto_hide);

        let _ = std::fs::remove_dir_all(&dir);
    }
}
