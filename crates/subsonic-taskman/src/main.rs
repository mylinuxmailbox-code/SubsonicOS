//! Subsonic Task Manager binary.
//! - Default build: prints RAM snapshot (if `/proc/meminfo` available) and honest GPU status.
//! - `--features gtk-ui` on Linux: lightweight GTK4 process & memory viewer (pauses when unfocused).

use std::path::Path;
use subsonic_taskman::{read_gpu_busy_percent, read_meminfo};

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod ui {
    use gtk4::prelude::*;
    use gtk4::{
        Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation, ScrolledWindow,
    };
    use std::path::Path;
    use std::rc::Rc;
    use subsonic_taskman::{list_processes, read_gpu_busy_percent, read_meminfo};

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.taskman")
            .build();

        app.connect_activate(|app| {
            let root = GtkBox::new(Orientation::Vertical, 6);
            let header = GtkBox::new(Orientation::Horizontal, 8);
            let summary = Label::new(Some("Loading…"));
            let refresh_btn = Button::with_label("Refresh");
            header.append(&summary);
            header.append(&refresh_btn);

            let scroller = ScrolledWindow::new();
            scroller.set_vexpand(true);
            let list_box = GtkBox::new(Orientation::Vertical, 2);
            scroller.set_child(Some(&list_box));
            root.append(&header);
            root.append(&scroller);

            let refresh: Rc<dyn Fn()> = {
                let summary = summary.clone();
                let list_box = list_box.clone();
                Rc::new(move || {
                    while let Some(c) = list_box.first_child() {
                        list_box.remove(&c);
                    }
                    let mem_text = match read_meminfo() {
                        Some(m) => format!(
                            "RAM: {} / {} MB ({}%)",
                            m.used_kb() / 1024,
                            m.total_kb / 1024,
                            m.used_percent()
                        ),
                        None => "RAM: unavailable".to_string(),
                    };
                    let gpu_text = match read_gpu_busy_percent(Path::new("/sys/class/drm")) {
                        Some(p) => format!("GPU: {p}%"),
                        None => "GPU: N/A (driver does not expose metric)".to_string(),
                    };
                    summary.set_text(&format!("{mem_text}  ·  {gpu_text}"));

                    for proc in list_processes(Path::new("/proc")).into_iter().take(60) {
                        let line = format!("{:>6}  {:>7} KB  {}", proc.pid, proc.rss_kb, proc.name);
                        list_box.append(&Label::new(Some(&line)));
                    }
                })
            };
            refresh();

            let r_c = refresh.clone();
            refresh_btn.connect_clicked(move |_| r_c());

            let win = ApplicationWindow::builder()
                .application(app)
                .title("Subsonic Task Manager")
                .default_width(680)
                .default_height(520)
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
        let mem = read_meminfo()
            .map(|m| format!("{} / {} MB", m.used_kb() / 1024, m.total_kb / 1024))
            .unwrap_or_else(|| "unavailable on non-Linux host".to_string());
        let gpu = read_gpu_busy_percent(Path::new("/sys/class/drm"))
            .map(|p| format!("{p}%"))
            .unwrap_or_else(|| "not exposed".to_string());
        println!("subsonic-taskman core ready (mem={mem}, gpu={gpu})");
    }
}
