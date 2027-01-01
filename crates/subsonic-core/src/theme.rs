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
/// Follows Helium Pro Skill: single-layer glass, calm system sans, damped GPU-only motion.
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
            glass_opacity: 0.74,
        }
    }
}

/// Shared Helium-Pro GTK4 CSS for all SubsonicOS applications.
/// Zero glass-on-glass, zero neon/glows, GPU-only `transform`/`opacity` damped transitions,
/// and full `reduced_motion` compliance.
pub fn render_app_css(
    appearance: AppearanceMode,
    accent_hex: &str,
    reduced_motion: bool,
    tokens: &ThemeTokens,
) -> String {
    let (bg_hex, fg_hex, muted_alpha, hover_alpha) = match appearance {
        AppearanceMode::Light => ("#F8FAFC", "#0F172A", "0.62", "0.08"),
        AppearanceMode::Dark | AppearanceMode::System => ("#11151D", "#F1F5F9", "0.64", "0.10"),
    };
    let radius = tokens.corner_radius_px;
    let pill = tokens.pill_radius_px;
    let motion = if reduced_motion {
        "transition: none;"
    } else {
        "transition: opacity 180ms cubic-bezier(0.16, 1, 0.3, 1), transform 140ms cubic-bezier(0.16, 1, 0.3, 1);"
    };
    let press = if reduced_motion {
        ""
    } else {
        "button:active { transform: scale(0.97); }"
    };

    format!(
        r#"
window.subsonic-app {{
    background-color: {bg_hex};
    color: {fg_hex};
    font-family: "Inter", "SF Pro Text", "SF Pro Display", "DejaVu Sans", sans-serif;
    font-size: 13px;
}}
window.subsonic-app button {{
    border-radius: {pill}px;
    padding: 6px 12px;
    background-color: rgba(128, 128, 128, {hover_alpha});
    border: none;
    {motion}
}}
window.subsonic-app button:hover {{
    background-color: rgba(128, 128, 128, 0.16);
}}
{press}
window.subsonic-app button.subsonic-primary {{
    background-color: {accent_hex};
    color: #FFFFFF;
}}
window.subsonic-app entry {{
    border-radius: {radius}px;
    padding: 6px 12px;
    border: 1px solid rgba(128, 128, 128, 0.20);
}}
window.subsonic-app label.subsonic-muted {{
    opacity: {muted_alpha};
    font-size: 11px;
}}
window.subsonic-app label.subsonic-title {{
    font-size: 20px;
    font-weight: 600;
}}
"#
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_css_respects_reduced_motion_and_appearance() {
        let normal = render_app_css(AppearanceMode::Dark, "#4C8EFF", false, &ThemeTokens::default());
        assert!(normal.contains("cubic-bezier(0.16, 1, 0.3, 1)"));
        assert!(normal.contains("scale(0.97)"));
        let reduced = render_app_css(AppearanceMode::Light, "#1188FF", true, &ThemeTokens::default());
        assert!(reduced.contains("transition: none;"));
        assert!(!reduced.contains("scale(0.97)"));
        assert!(reduced.contains("#F8FAFC"));
    }
}
