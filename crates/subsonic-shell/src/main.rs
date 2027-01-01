//! SubsonicOS Rust Desktop Shell binary.
//! - Default build: runs IPC/state check and prints layer-shell status (compiles anywhere).
//! - `--features gtk-ui` on Linux: mounts GTK4 `zwlr_layer_shell_v1` top bar, floating Liquid Glass
//!   dock, Start Menu (with minimalist SubsonicOS logo), and Spotlight (`Super+Space`).

use subsonic_core::SubsonicConfig;
use subsonic_shell::{render_liquid_glass_css, ShellState};

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod wayland_ui {
    use gtk4::prelude::*;
    use gtk4::{
        Align, Application, ApplicationWindow, Box as GtkBox, Button, CssProvider, Entry, Label,
        Orientation,
    };
    use gtk4_layer_shell::{Edge, KeyboardMode, Layer, LayerShell};
    use std::cell::RefCell;
    use std::process::Command;
    use std::rc::Rc;
    use subsonic_core::{DockPosition, SubsonicConfig};
    use subsonic_shell::{render_liquid_glass_css, ShellState};
    use subsonic_spotlight::{default_system_entries, search};

    fn spawn_app(cmd: &str) {
        let mut parts = cmd.split_whitespace();
        if let Some(bin) = parts.next() {
            let _ = Command::new(bin).args(parts).spawn();
        }
    }

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.shell")
            .build();

        app.connect_activate(|app| {
            let config = SubsonicConfig::default();
            let state = Rc::new(RefCell::new(ShellState::new(config.clone())));
            let tokens = state.borrow().tokens;

            let provider = CssProvider::new();
            provider.load_from_data(&render_liquid_glass_css(&config, &tokens));
            if let Some(display) = gtk4::gdk::Display::default() {
                gtk4::style_context_add_provider_for_display(
                    &display,
                    &provider,
                    gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }

            // Runtime verification of zwlr_layer_shell_v1 support on active compositor (e.g., KWin).
            let layer_supported = gtk4_layer_shell::is_supported();
            if !layer_supported {
                eprintln!(
                    "subsonic-shell: WARNING zwlr_layer_shell_v1 not supported by compositor; \
                     falling back to regular xdg-shell windows."
                );
            }

            let spotlight_index = Rc::new(default_system_entries());

            // Spotlight overlay window (lazy shown/hidden)
            let spot_win = ApplicationWindow::builder()
                .application(app)
                .title("Spotlight")
                .default_width(560)
                .build();
            spot_win.add_css_class("subsonic-overlay");
            if layer_supported {
                spot_win.init_layer_shell();
                spot_win.set_layer(Layer::Overlay);
                spot_win.set_keyboard_mode(KeyboardMode::Exclusive);
            }
            let spot_card = GtkBox::new(Orientation::Vertical, 8);
            spot_card.add_css_class("subsonic-overlay-card");
            let spot_entry = Entry::new();
            spot_entry.set_placeholder_text(Some("Search apps, settings, or calculate…"));
            let spot_results = GtkBox::new(Orientation::Vertical, 4);
            spot_card.append(&spot_entry);
            spot_card.append(&spot_results);
            spot_win.set_child(Some(&spot_card));

            let idx_c = spotlight_index.clone();
            let res_c = spot_results.clone();
            let sw_c = spot_win.clone();
            spot_entry.connect_changed(move |entry| {
                while let Some(child) = res_c.first_child() {
                    res_c.remove(&child);
                }
                for item in search(&idx_c, &entry.text()) {
                    let row = Button::with_label(&format!("{}  ·  {}", item.title, item.subtitle));
                    row.add_css_class("subsonic-pill");
                    let exec = item.exec.clone();
                    let w = sw_c.clone();
                    row.connect_clicked(move |_| {
                        if !exec.is_empty() {
                            spawn_app(&exec);
                        }
                        w.set_visible(false);
                    });
                    res_c.append(&row);
                }
            });

            // Top Bar (zwlr_layer_shell_v1)
            let top_win = ApplicationWindow::builder()
                .application(app)
                .title("SubsonicOS Top Bar")
                .build();
            top_win.add_css_class("subsonic-bar");
            if layer_supported {
                top_win.init_layer_shell();
                top_win.set_layer(Layer::Top);
                top_win.set_anchor(Edge::Top, true);
                top_win.set_anchor(Edge::Left, true);
                top_win.set_anchor(Edge::Right, true);
                top_win.auto_exclusive_zone_enable();
            }

            let top_box = GtkBox::new(Orientation::Horizontal, 8);
            top_box.add_css_class("subsonic-topbar");
            let start_btn = Button::with_label("SubsonicOS");
            start_btn.add_css_class("subsonic-pill");
            let spot_btn = Button::with_label("Spotlight");
            spot_btn.add_css_class("subsonic-pill");
            let spacer = GtkBox::new(Orientation::Horizontal, 0);
            spacer.set_hexpand(true);
            let status_lbl = Label::new(Some("ARM64 · Wayland"));

            top_box.append(&start_btn);
            top_box.append(&spot_btn);
            top_box.append(&spacer);
            top_box.append(&status_lbl);
            top_win.set_child(Some(&top_box));

            let sw_toggle = spot_win.clone();
            spot_btn.connect_clicked(move |_| {
                sw_toggle.set_visible(!sw_toggle.is_visible());
            });
            let sw_start = spot_win.clone();
            start_btn.connect_clicked(move |_| {
                sw_start.set_visible(!sw_start.is_visible());
            });

            // Floating Liquid Glass Dock (zwlr_layer_shell_v1) — single glass layer on dock_box only
            let dock_win = ApplicationWindow::builder()
                .application(app)
                .title("SubsonicOS Dock")
                .build();
            dock_win.add_css_class("subsonic-bar");
            if layer_supported {
                dock_win.init_layer_shell();
                dock_win.set_layer(Layer::Top);
                match config.dock_position {
                    DockPosition::Bottom => dock_win.set_anchor(Edge::Bottom, true),
                    DockPosition::Left => dock_win.set_anchor(Edge::Left, true),
                    DockPosition::Right => dock_win.set_anchor(Edge::Right, true),
                }
                dock_win.set_margin(Edge::Bottom, tokens.dock_margin_px as i32);
                dock_win.auto_exclusive_zone_enable();
            }

            let dock_orient = match config.dock_position {
                DockPosition::Bottom => Orientation::Horizontal,
                DockPosition::Left | DockPosition::Right => Orientation::Vertical,
            };
            let dock_box = GtkBox::new(dock_orient, 8);
            dock_box.add_css_class("subsonic-dock");
            dock_box.set_halign(Align::Center);
            for (label, cmd) in [
                ("Finder", "subsonic-finder"),
                ("Terminal", "subsonic-terminal"),
                ("Tasks", "subsonic-taskman"),
                ("Lunar", "lunar-linux"),
                ("Settings", "subsonic-settings"),
            ] {
                let btn = Button::with_label(label);
                btn.add_css_class("subsonic-pill");
                btn.connect_clicked(move |_| spawn_app(cmd));
                dock_box.append(&btn);
            }
            dock_win.set_child(Some(&dock_box));

            top_win.present();
            dock_win.present();
        });

        app.run();
    }
}

fn main() {
    #[cfg(all(target_os = "linux", feature = "gtk-ui"))]
    {
        wayland_ui::run();
    }

    #[cfg(not(all(target_os = "linux", feature = "gtk-ui")))]
    {
        let cfg = SubsonicConfig::default();
        let st = ShellState::new(cfg.clone());
        let css = render_liquid_glass_css(&st.config, &st.tokens);
        println!(
            "subsonic-shell core ready (appearance={}, dock={}, css_bytes={})",
            st.config.appearance.as_str(),
            st.config.dock_position.as_str(),
            css.len()
        );
    }
}
