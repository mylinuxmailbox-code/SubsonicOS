//! Subsonic Settings binary.
//! - Default build: displays active config summary.
//! - `--features gtk-ui` on Linux: opens Apple System Settings-inspired GTK4 settings window.

use subsonic_core::{SubsonicConfig, IDLE_DESKTOP_RAM_BUDGET_MB, TARGET_ARCH};

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod ui {
    use gtk4::prelude::*;
    use gtk4::{Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation};
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use subsonic_core::{
        theme::render_app_css, AppearanceMode, DockPosition, SubsonicConfig, ThemeTokens,
        DEFAULT_CONFIG_DIR,
    };
    use subsonic_ipc::default_socket_path;
    use subsonic_settings::{apply_appearance, apply_dock, save_and_notify};

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.settings")
            .build();

        app.connect_activate(|app| {
            let cfg_path = PathBuf::from(DEFAULT_CONFIG_DIR).join("config.kv");
            let sock_path = default_socket_path();
            let config = Rc::new(RefCell::new(
                SubsonicConfig::load_from(&cfg_path).unwrap_or_default(),
            ));

            let provider = gtk4::CssProvider::new();
            {
                let c = config.borrow();
                provider.load_from_data(&render_app_css(
                    c.appearance,
                    &c.accent_hex,
                    c.reduced_motion,
                    &ThemeTokens::default(),
                ));
            }
            if let Some(display) = gtk4::gdk::Display::default() {
                gtk4::style_context_add_provider_for_display(
                    &display,
                    &provider,
                    gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
                );
            }

            let root = GtkBox::new(Orientation::Vertical, 12);
            root.set_margin_top(20);
            root.set_margin_bottom(20);
            root.set_margin_start(20);
            root.set_margin_end(20);
            let title = Label::new(Some("Settings"));
            title.add_css_class("subsonic-title");
            let status = Label::new(Some("Appearance & Dock"));
            status.add_css_class("subsonic-muted");
            root.append(&title);
            let row_app = GtkBox::new(Orientation::Horizontal, 6);
            for (lbl, mode) in [
                ("System", AppearanceMode::System),
                ("Light", AppearanceMode::Light),
                ("Dark", AppearanceMode::Dark),
            ] {
                let b = Button::with_label(lbl);
                let c = config.clone();
                let cp = cfg_path.clone();
                let sp = sock_path.clone();
                let st = status.clone();
                b.connect_clicked(move |_| {
                    apply_appearance(&mut c.borrow_mut(), mode);
                    match save_and_notify(&c.borrow(), &cp, &sp) {
                        Ok(_) => st.set_text(&format!("Saved appearance={}", mode.as_str())),
                        Err(e) => st.set_text(&format!("Save failed: {e}")),
                    }
                });
                row_app.append(&b);
            }

            let row_dock = GtkBox::new(Orientation::Horizontal, 6);
            for (lbl, pos) in [
                ("Dock Bottom", DockPosition::Bottom),
                ("Dock Left", DockPosition::Left),
                ("Dock Right", DockPosition::Right),
            ] {
                let b = Button::with_label(lbl);
                let c = config.clone();
                let cp = cfg_path.clone();
                let sp = sock_path.clone();
                let st = status.clone();
                b.connect_clicked(move |_| {
                    let hide = c.borrow().dock_auto_hide;
                    apply_dock(&mut c.borrow_mut(), pos, hide);
                    match save_and_notify(&c.borrow(), &cp, &sp) {
                        Ok(_) => st.set_text(&format!("Saved dock={}", pos.as_str())),
                        Err(e) => st.set_text(&format!("Save failed: {e}")),
                    }
                });
                row_dock.append(&b);
            }

            root.append(&status);
            root.append(&row_app);
            root.append(&row_dock);

            let win = ApplicationWindow::builder()
                .application(app)
                .title("Subsonic Settings")
                .default_width(680)
                .default_height(460)
                .child(&root)
                .build();
            win.add_css_class("subsonic-app");
            win.present();
        });

        app.run();
    }
}

fn main() {
    #[cfg(all(target_os = "linux", feature = "gtk-ui"))]
    {
        ui::run();
    }
    #[cfg(not(all(target_os = "linux", feature = "gtk-ui")))]
    {
        let cfg = SubsonicConfig::default();
        println!(
            "subsonic-settings core ready (arch={TARGET_ARCH}, appearance={}, dock={}, ram_budget={}MB)",
            cfg.appearance.as_str(),
            cfg.dock_position.as_str(),
            IDLE_DESKTOP_RAM_BUDGET_MB
        );
    }
}
