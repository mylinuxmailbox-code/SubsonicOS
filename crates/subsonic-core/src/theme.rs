#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppearanceMode {
    System,
    Light,
    Dark,
}

impl AppearanceMode {
    pub const fn as_str(self) -> &'static str {
        match self {
            AppearanceMode::System => "system",
            AppearanceMode::Light => "light",
            AppearanceMode::Dark => "dark",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "system" => Some(AppearanceMode::System),
            "light" => Some(AppearanceMode::Light),
            "dark" => Some(AppearanceMode::Dark),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DockPosition {
    Bottom,
    Left,
    Right,
}

impl DockPosition {
    pub const fn as_str(self) -> &'static str {
        match self {
            DockPosition::Bottom => "bottom",
            DockPosition::Left => "left",
            DockPosition::Right => "right",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "bottom" => Some(DockPosition::Bottom),
            "left" => Some(DockPosition::Left),
            "right" => Some(DockPosition::Right),
            _ => None,
        }
    }
}

/// Shared design tokens rendered to GTK4 CSS and KWin styling.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ThemeTokens {
    pub corner_radius_px: u16,
    pub pill_radius_px: u16,
    pub top_bar_height_px: u16,
    pub dock_margin_px: u16,
    pub glass_opacity: f32,
}

impl Default for ThemeTokens {
    fn default() -> Self {
        Self {
            corner_radius_px: 14,
            pill_radius_px: 999,
            top_bar_height_px: 30,
            dock_margin_px: 10,
            glass_opacity: 0.72,
        }
    }
}
