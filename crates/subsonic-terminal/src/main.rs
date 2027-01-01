//! Subsonic Terminal binary.
//! - Default build: prints shell/scrollback configuration (compiles anywhere).
//! - `--features gtk-ui` on Linux: opens a lightweight GTK4 terminal window backed by a shell subprocess.

use subsonic_terminal::{default_shell, DEFAULT_SCROLLBACK_LINES};

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod ui {
    use gtk4::prelude::*;
    use gtk4::{
        Application, ApplicationWindow, Box as GtkBox, Entry, Orientation, ScrolledWindow, TextView,
    };
    use std::cell::RefCell;
    use std::process::Command;
    use std::rc::Rc;
    use subsonic_terminal::{default_shell, ScrollbackBuffer};

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.terminal")
            .build();

        app.connect_activate(|app| {
            let shell = default_shell();
            let buffer_state = Rc::new(RefCell::new(ScrollbackBuffer::default()));
            buffer_state
                .borrow_mut()
                .push_line(format!("Subsonic Terminal · shell={shell}"));

            let root = GtkBox::new(Orientation::Vertical, 4);
            let scroller = ScrolledWindow::new();
            scroller.set_vexpand(true);
            let text_view = TextView::new();
            text_view.set_editable(false);
            text_view.set_monospace(true);
            text_view.buffer().set_text(&buffer_state.borrow().as_text());
            scroller.set_child(Some(&text_view));

            let input = Entry::new();
            input.set_placeholder_text(Some("Enter shell command…"));
            root.append(&scroller);
            root.append(&input);

            let tv = text_view.clone();
            let st = buffer_state.clone();
            input.connect_activate(move |entry| {
                let cmd = entry.text().to_string();
                if cmd.trim().is_empty() {
                    return;
                }
                entry.set_text("");
                st.borrow_mut().push_line(format!("$ {cmd}"));
                match Command::new(&shell).arg("-c").arg(&cmd).output() {
                    Ok(out) => {
                        let stdout = String::from_utf8_lossy(&out.stdout);
                        let stderr = String::from_utf8_lossy(&out.stderr);
                        if !stdout.is_empty() {
                            st.borrow_mut().push_chunk(stdout.trim_end());
                        }
                        if !stderr.is_empty() {
                            st.borrow_mut().push_chunk(stderr.trim_end());
                        }
                    }
                    Err(e) => {
                        st.borrow_mut().push_line(format!("error: {e}"));
                    }
                }
                tv.buffer().set_text(&st.borrow().as_text());
            });

            let win = ApplicationWindow::builder()
                .application(app)
                .title("Subsonic Terminal")
                .default_width(820)
                .default_height(520)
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
        println!(
            "subsonic-terminal core ready (shell={}, max_scrollback={})",
            default_shell(),
            DEFAULT_SCROLLBACK_LINES
        );
    }
}
