//! SubsonicOS First-Boot Onboarding CLI / GTK4 window.

use subsonic_hwdetect::HardwareReport;
use subsonic_onboarding::OnboardingState;

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod ui {
    use gtk4::prelude::*;
    use gtk4::{Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation};
    use std::cell::RefCell;
    use std::path::PathBuf;
    use std::rc::Rc;
    use subsonic_core::{AppearanceMode, DEFAULT_CONFIG_DIR};
    use subsonic_hwdetect::HardwareReport;
    use subsonic_onboarding::OnboardingState;

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.onboarding")
            .build();
        app.connect_activate(|app| {
            let report = HardwareReport::scan_system();
            let state = Rc::new(RefCell::new(OnboardingState::new(report.propose_packages())));

            let root = GtkBox::new(Orientation::Vertical, 12);
            root.append(&Label::new(Some("SubsonicOS")));
            root.append(&Label::new(Some(&format!(
                "Detected: {} ({} devices)",
                report.cpu_model,
                report.devices.len()
            ))));

            let app_row = GtkBox::new(Orientation::Horizontal, 8);
            for (lbl, mode) in [
                ("System", AppearanceMode::System),
                ("Light", AppearanceMode::Light),
                ("Dark", AppearanceMode::Dark),
            ] {
                let b = Button::with_label(lbl);
                let s = state.clone();
                b.connect_clicked(move |_| s.borrow_mut().set_appearance(mode));
                app_row.append(&b);
            }
            root.append(&app_row);

            let finish_btn = Button::with_label("Finish Setup");
            let s_fin = state.clone();
            let app_c = app.clone();
            finish_btn.connect_clicked(move |_| {
                let cfg_path = PathBuf::from(DEFAULT_CONFIG_DIR).join("config.kv");
                let marker = PathBuf::from(DEFAULT_CONFIG_DIR).join("firstboot.done");
                let _ = s_fin.borrow().complete(&cfg_path, &marker);
                app_c.quit();
            });
            root.append(&finish_btn);

            let win = ApplicationWindow::builder()
                .application(app)
                .title("Welcome to SubsonicOS")
                .default_width(820)
                .default_height(560)
                .child(&root)
                .build();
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
        let report = HardwareReport::scan_system();
        let st = OnboardingState::new(report.propose_packages());
        println!(
            "subsonic-onboarding core ready (arch={}, cpu={}, devices={}, proposed_pkgs={})",
            report.arch,
            report.cpu_model,
            report.devices.len(),
            st.proposals.len()
        );
    }
}
