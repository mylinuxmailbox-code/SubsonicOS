//! Core state, Liquid Glass CSS token generator, and notification queue for `subsonic-shell`.
//! Kept GUI-toolkit agnostic so logic compiles and unit-tests on every host.

use std::collections::VecDeque;
use subsonic_core::{AppearanceMode, DockPosition, SubsonicConfig, ThemeTokens};
use subsonic_ipc::{IpcCommand, IpcResponse};

pub const MAX_NOTIFICATIONS: usize = 32;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NotificationItem {
    pub title: String,
    pub body: String,
}

#[derive(Debug)]
pub struct ShellState {
    pub config: SubsonicConfig,
    pub tokens: ThemeTokens,
    pub start_menu_open: bool,
    pub spotlight_open: bool,
    pub notifications: VecDeque<NotificationItem>,
}

impl Default for ShellState {
    fn default() -> Self {
        Self::new(SubsonicConfig::default())
    }
}

impl ShellState {
    pub fn new(config: SubsonicConfig) -> Self {
        Self {
            config,
            tokens: ThemeTokens::default(),
            start_menu_open: false,
            spotlight_open: false,
            notifications: VecDeque::new(),
        }
    }

    pub fn handle_command(&mut self, cmd: IpcCommand) -> IpcResponse {
        match cmd {
            IpcCommand::Ping => IpcResponse::Ok("pong".to_string()),
            IpcCommand::ToggleStartMenu => {
                self.start_menu_open = !self.start_menu_open;
                if self.start_menu_open {
                    self.spotlight_open = false;
                }
                IpcResponse::Ok(format!("start={}", self.start_menu_open))
            }
            IpcCommand::ToggleSpotlight => {
                self.spotlight_open = !self.spotlight_open;
                if self.spotlight_open {
                    self.start_menu_open = false;
                }
                IpcResponse::Ok(format!("spotlight={}", self.spotlight_open))
            }
            IpcCommand::SetDockAutoHide(enabled) => {
                self.config.dock_auto_hide = enabled;
                IpcResponse::Ok(format!("dock_auto_hide={enabled}"))
            }
            IpcCommand::Notify { title, body } => {
                if self.notifications.len() >= MAX_NOTIFICATIONS {
                    self.notifications.pop_front();
                }
                self.notifications.push_back(NotificationItem { title, body });
                IpcResponse::Ok(format!("queued={}", self.notifications.len()))
            }
            IpcCommand::ReloadTheme => IpcResponse::Ok("theme_reloaded".to_string()),
            IpcCommand::Status => IpcResponse::Ok(format!(
                "appearance={} dock={} auto_hide={} start={} spotlight={} notifs={}",
                self.config.appearance.as_str(),
                self.config.dock_position.as_str(),
                self.config.dock_auto_hide,
                self.start_menu_open,
                self.spotlight_open,
                self.notifications.len()
            )),
        }
    }
}

/// Generate restrained Liquid Glass GTK4 CSS from SubsonicOS design tokens.
pub fn render_liquid_glass_css(config: &SubsonicConfig, tokens: &ThemeTokens) -> String {
    let (surface_rgb, fg_hex, border_alpha) = match config.appearance {
        AppearanceMode::Light => ("248, 250, 252", "#0F172A", "0.10"),
        AppearanceMode::Dark | AppearanceMode::System => ("22, 26, 34", "#F1F5F9", "0.14"),
    };
    let dock_radius = tokens.corner_radius_px + 4;
    let bar_h = tokens.top_bar_height_px;
    let margin = tokens.dock_margin_px;
    let opacity = tokens.glass_opacity;
    let accent = &config.accent_hex;
    let dock_pad = match config.dock_position {
        DockPosition::Bottom => "6px 12px",
        DockPosition::Left | DockPosition::Right => "12px 6px",
    };
    let motion = if config.reduced_motion {
        "transition: none;"
    } else {
        "transition: opacity 180ms cubic-bezier(0.16, 1, 0.3, 1), transform 140ms cubic-bezier(0.16, 1, 0.3, 1);"
    };
    let press = if config.reduced_motion {
        ""
    } else {
        ".subsonic-pill:active { transform: scale(0.97); }"
    };

    format!(
        r#"
window.subsonic-bar, window.subsonic-dock, window.subsonic-overlay {{
    background-color: transparent;
    color: {fg_hex};
    font-family: "Inter", "SF Pro Display", "DejaVu Sans", sans-serif;
    font-size: 12.5px;
}}
.subsonic-topbar {{
    min-height: {bar_h}px;
    padding: 2px 12px;
    background-color: rgba({surface_rgb}, {opacity});
    border-bottom: 1px solid rgba(255, 255, 255, {border_alpha});
}}
.subsonic-dock {{
    margin: {margin}px;
    padding: {dock_pad};
    border-radius: {dock_radius}px;
    background-color: rgba({surface_rgb}, {opacity});
    border: 1px solid rgba(255, 255, 255, {border_alpha});
}}
.subsonic-pill {{
    border-radius: {pill}px;
    padding: 4px 10px;
    background-color: transparent;
    border: none;
    {motion}
}}
.subsonic-pill:hover {{
    background-color: rgba(255, 255, 255, 0.10);
}}
{press}
.subsonic-accent {{
    background-color: {accent};
    color: #FFFFFF;
}}
.subsonic-overlay-card {{
    border-radius: {dock_radius}px;
    padding: 12px;
    background-color: rgba({surface_rgb}, 0.88);
    border: 1px solid rgba(255, 255, 255, {border_alpha});
}}
"#,
        pill = tokens.pill_radius_px
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shell_state_handles_ipc_commands() {
        let mut st = ShellState::default();
        assert_eq!(
            st.handle_command(IpcCommand::ToggleStartMenu),
            IpcResponse::Ok("start=true".to_string())
        );
        assert!(st.start_menu_open);
        assert_eq!(
            st.handle_command(IpcCommand::ToggleSpotlight),
            IpcResponse::Ok("spotlight=true".to_string())
        );
        assert!(!st.start_menu_open);
        assert!(st.spotlight_open);
    }

    #[test]
    fn css_generator_reflects_appearance_and_accent() {
        let mut cfg = SubsonicConfig::default();
        cfg.appearance = AppearanceMode::Light;
        cfg.accent_hex = "#1188FF".to_string();
        let css = render_liquid_glass_css(&cfg, &ThemeTokens::default());
        assert!(css.contains("#0F172A"));
        assert!(css.contains("#1188FF"));
    }

    #[test]
    fn notification_queue_is_bounded() {
        let mut st = ShellState::default();
        for i in 0..(MAX_NOTIFICATIONS + 5) {
            st.handle_command(IpcCommand::Notify {
                title: format!("n{i}"),
                body: String::new(),
            });
        }
        assert_eq!(st.notifications.len(), MAX_NOTIFICATIONS);
        assert_eq!(st.notifications.front().unwrap().title, "n5");
    }
}
