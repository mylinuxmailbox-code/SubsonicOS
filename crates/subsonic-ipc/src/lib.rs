//! Lightweight line-framed IPC over Unix domain sockets.
//! Keeps desktop shell communication event-driven with zero extra crate dependencies.

use std::io::{self, BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::{Path, PathBuf};
use subsonic_core::DEFAULT_RUNTIME_DIR;

pub const DEFAULT_SOCKET_NAME: &str = "shell.sock";
pub const MAX_MESSAGE_BYTES: usize = 4096;

pub fn default_socket_path() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_RUNTIME_DIR") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("subsonic").join(DEFAULT_SOCKET_NAME);
        }
    }
    Path::new(DEFAULT_RUNTIME_DIR).join(DEFAULT_SOCKET_NAME)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcCommand {
    Ping,
    ReloadTheme,
    ToggleStartMenu,
    ToggleSpotlight,
    SetDockAutoHide(bool),
    Notify { title: String, body: String },
    Status,
}

impl IpcCommand {
    pub fn encode(&self) -> String {
        match self {
            IpcCommand::Ping => "PING\n".to_string(),
            IpcCommand::ReloadTheme => "RELOAD_THEME\n".to_string(),
            IpcCommand::ToggleStartMenu => "TOGGLE_START\n".to_string(),
            IpcCommand::ToggleSpotlight => "TOGGLE_SPOTLIGHT\n".to_string(),
            IpcCommand::SetDockAutoHide(v) => format!("DOCK_AUTOHIDE {}\n", if *v { 1 } else { 0 }),
            IpcCommand::Notify { title, body } => {
                format!(
                    "NOTIFY {}\t{}\n",
                    sanitize_field(title),
                    sanitize_field(body)
                )
            }
            IpcCommand::Status => "STATUS\n".to_string(),
        }
    }

    pub fn decode(line: &str) -> Result<Self, String> {
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if trimmed.len() > MAX_MESSAGE_BYTES {
            return Err("message exceeds max size".to_string());
        }
        if trimmed == "PING" {
            return Ok(IpcCommand::Ping);
        }
        if trimmed == "RELOAD_THEME" {
            return Ok(IpcCommand::ReloadTheme);
        }
        if trimmed == "TOGGLE_START" {
            return Ok(IpcCommand::ToggleStartMenu);
        }
        if trimmed == "TOGGLE_SPOTLIGHT" {
            return Ok(IpcCommand::ToggleSpotlight);
        }
        if trimmed == "STATUS" {
            return Ok(IpcCommand::Status);
        }
        if let Some(rest) = trimmed.strip_prefix("DOCK_AUTOHIDE ") {
            return match rest {
                "1" | "true" => Ok(IpcCommand::SetDockAutoHide(true)),
                "0" | "false" => Ok(IpcCommand::SetDockAutoHide(false)),
                _ => Err(format!("invalid DOCK_AUTOHIDE value: {rest}")),
            };
        }
        if let Some(rest) = trimmed.strip_prefix("NOTIFY ") {
            let (title, body) = rest.split_once('\t').unwrap_or((rest, ""));
            return Ok(IpcCommand::Notify {
                title: title.to_string(),
                body: body.to_string(),
            });
        }
        Err(format!("unknown IPC command: {trimmed}"))
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IpcResponse {
    Ok(String),
    Err(String),
}

impl IpcResponse {
    pub fn encode(&self) -> String {
        match self {
            IpcResponse::Ok(msg) => format!("OK {}\n", sanitize_field(msg)),
            IpcResponse::Err(msg) => format!("ERR {}\n", sanitize_field(msg)),
        }
    }

    pub fn decode(line: &str) -> Result<Self, String> {
        let trimmed = line.trim_end_matches(&['\r', '\n'][..]);
        if let Some(msg) = trimmed.strip_prefix("OK ") {
            Ok(IpcResponse::Ok(msg.to_string()))
        } else if trimmed == "OK" {
            Ok(IpcResponse::Ok(String::new()))
        } else if let Some(msg) = trimmed.strip_prefix("ERR ") {
            Ok(IpcResponse::Err(msg.to_string()))
        } else {
            Err(format!("invalid IPC response: {trimmed}"))
        }
    }
}

fn sanitize_field(input: &str) -> String {
    input
        .chars()
        .map(|c| match c {
            '\n' | '\r' | '\t' => ' ',
            other => other,
        })
        .collect()
}

/// Send one command synchronously to a listening Unix socket and read one line response.
pub fn send_command(socket_path: &Path, command: &IpcCommand) -> io::Result<IpcResponse> {
    let mut stream = UnixStream::connect(socket_path)?;
    stream.write_all(command.encode().as_bytes())?;
    stream.flush()?;
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    IpcResponse::decode(&line).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::net::UnixListener;
    use std::thread;

    #[test]
    fn command_round_trip_and_sanitization() {
        let cmd = IpcCommand::Notify {
            title: "Hello\nWorld".to_string(),
            body: "Tab\there".to_string(),
        };
        let encoded = cmd.encode();
        let decoded = IpcCommand::decode(&encoded).expect("decode");
        assert_eq!(
            decoded,
            IpcCommand::Notify {
                title: "Hello World".to_string(),
                body: "Tab here".to_string(),
            }
        );
        assert_eq!(
            IpcCommand::decode(&IpcCommand::SetDockAutoHide(true).encode()).unwrap(),
            IpcCommand::SetDockAutoHide(true)
        );
        assert!(IpcCommand::decode("BOGUS").is_err());
    }

    #[test]
    fn unix_socket_round_trip() {
        let dir = std::env::temp_dir().join(format!("subsonic-ipc-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let sock = dir.join("shell.sock");

        let listener = UnixListener::bind(&sock).unwrap();
        let handle = thread::spawn(move || {
            let (mut conn, _) = listener.accept().unwrap();
            let mut reader = BufReader::new(conn.try_clone().unwrap());
            let mut line = String::new();
            reader.read_line(&mut line).unwrap();
            let cmd = IpcCommand::decode(&line).unwrap();
            assert_eq!(cmd, IpcCommand::Ping);
            conn.write_all(IpcResponse::Ok("pong".to_string()).encode().as_bytes())
                .unwrap();
        });

        let resp = send_command(&sock, &IpcCommand::Ping).unwrap();
        assert_eq!(resp, IpcResponse::Ok("pong".to_string()));
        handle.join().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
    }
}
