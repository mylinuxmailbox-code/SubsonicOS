//! Subsonic Finder binary.
//! - Default build: prints directory entry count for current directory.
//! - `--features gtk-ui` on Linux: opens a lightweight GTK4 file manager window.

use std::env;
use subsonic_finder::list_directory;

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod ui {
    use gtk4::prelude::*;
    use gtk4::{
        Application, ApplicationWindow, Box as GtkBox, Button, Label, Orientation, ScrolledWindow,
    };
    use std::cell::RefCell;
    use std::env;
    use std::path::PathBuf;
    use std::rc::Rc;
    use subsonic_finder::{format_size, list_directory};

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.finder")
            .build();

        app.connect_activate(|app| {
            let cwd = Rc::new(RefCell::new(
                env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("/")),
            ));

            let root = GtkBox::new(Orientation::Vertical, 6);
            let bar = GtkBox::new(Orientation::Horizontal, 6);
            let up_btn = Button::with_label("Up");
            let path_lbl = Label::new(Some(&cwd.borrow().display().to_string()));
            bar.append(&up_btn);
            bar.append(&path_lbl);

            let scroller = ScrolledWindow::new();
            scroller.set_vexpand(true);
            let list_box = GtkBox::new(Orientation::Vertical, 4);
            scroller.set_child(Some(&list_box));

            root.append(&bar);
            root.append(&scroller);

            let refresh: Rc<dyn Fn()> = {
                let cwd = cwd.clone();
                let list_box = list_box.clone();
                let path_lbl = path_lbl.clone();
                Rc::new(move || {
                    while let Some(c) = list_box.first_child() {
                        list_box.remove(&c);
                    }
                    let dir = cwd.borrow().clone();
                    path_lbl.set_text(&dir.display().to_string());
                    if let Ok(entries) = list_directory(&dir, false) {
                        for entry in entries {
                            let label = if entry.is_dir {
                                format!("[Dir]  {}", entry.name)
                            } else {
                                format!("       {}  ({})", entry.name, format_size(entry.size_bytes))
                            };
                            list_box.append(&Label::new(Some(&label)));
                        }
                    }
                })
            };
            refresh();

            let cwd_up = cwd.clone();
            let refresh_up = refresh.clone();
            up_btn.connect_clicked(move |_| {
                let parent = cwd_up.borrow().parent().map(|p| p.to_path_buf());
                if let Some(p) = parent {
                    *cwd_up.borrow_mut() = p;
                    refresh_up();
                }
            });

            let win = ApplicationWindow::builder()
                .application(app)
                .title("Subsonic Finder")
                .default_width(860)
                .default_height(560)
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
        let dir = env::current_dir().unwrap_or_else(|_| "/".into());
        let count = list_directory(&dir, false).map(|v| v.len()).unwrap_or(0);
        println!("subsonic-finder core ready (dir={}, entries={count})", dir.display());
    }
}
