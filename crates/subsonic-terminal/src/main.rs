//! Subsonic Terminal binary backed by a genuine POSIX interactive PTY (`openpty`).
//! - Default build: prints shell/scrollback configuration.
//! - `--features gtk-ui` on Linux: opens a lightweight GTK4 terminal window connected to `PtySession`.

use subsonic_terminal::{default_shell, DEFAULT_SCROLLBACK_LINES};

#[cfg(all(target_os = "linux", feature = "gtk-ui"))]
mod ui {
    use gtk4::glib::{self, ControlFlow};
    use gtk4::prelude::*;
    use gtk4::{
        Application, ApplicationWindow, Box as GtkBox, Entry, Orientation, ScrolledWindow, TextView,
    };
    use std::cell::RefCell;
    use std::rc::Rc;
    use std::time::Duration;
    use subsonic_terminal::{default_shell, PtySession, ScrollbackBuffer};

    pub fn run() {
        let app = Application::builder()
            .application_id("org.subsonic.terminal")
            .build();

        app.connect_activate(|app| {
            let shell = default_shell();
            let pty = match PtySession::spawn(&shell, 24, 80) {
                Ok(p) => Rc::new(RefCell::new(p)),
                Err(e) => {
                    eprintln!("subsonic-terminal: failed to open PTY: {e}");
                    return;
                }
            };
            let buffer_state = Rc::new(RefCell::new(ScrollbackBuffer::default()));

            let root = GtkBox::new(Orientation::Vertical, 4);
            let scroller = ScrolledWindow::new();
            scroller.set_vexpand(true);
            let text_view = TextView::new();
            text_view.set_editable(false);
            text_view.set_monospace(true);
            scroller.set_child(Some(&text_view));

            let input = Entry::new();
            input.set_placeholder_text(Some("Send line to interactive PTY…"));
            root.append(&scroller);
            root.append(&input);

            // Event-light reader drained only while terminal window is alive
            let pty_r = pty.clone();
            let st_r = buffer_state.clone();
            let tv_r = text_view.clone();
            glib::timeout_add_local(Duration::from_millis(30), move || {
                let mut chunk = [0u8; 4096];
                match pty_r.borrow().read_available(&mut chunk) {
                    Ok(n) if n > 0 => {
                        let text = String::from_utf8_lossy(&chunk[..n]);
                        st_r.borrow_mut().push_chunk(&text);
                        tv_r.buffer().set_text(&st_r.borrow().as_text());
                    }
                    _ => {}
                }
                ControlFlow::Continue
            });

            let pty_w = pty.clone();
            input.connect_activate(move |entry| {
                let mut line = entry.text().to_string();
                line.push('\n');
                entry.set_text("");
                let _ = pty_w.borrow().write_bytes(line.as_bytes());
            });

            let win = ApplicationWindow::builder()
                .application(app)
                .title("Subsonic Terminal")
                .default_width(820)
                .default_height(520)
                .child(&root)
                .build();
            win.add_css_class("subsonic-app");

            let pty_close = pty.clone();
            win.connect_close_request(move |_| {
                pty_close.borrow_mut().terminate();
                glib::Propagation::Proceed
            });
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
            "subsonic-terminal core ready (real POSIX PTY, shell={}, max_scrollback={})",
            default_shell(),
            DEFAULT_SCROLLBACK_LINES
        );
    }
}
