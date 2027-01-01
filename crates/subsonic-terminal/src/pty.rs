//! Genuine POSIX interactive PTY implementation (`openpty`, `setsid`, `TIOCSCTTY`, `TIOCSWINSZ`).
//! Uses `libc` directly for zero runtime bloat. Compiles on Linux and macOS.

use std::ffi::CString;
use std::io;
use std::os::fd::RawFd;
use std::ptr;

#[derive(Debug)]
pub struct PtySession {
    master_fd: RawFd,
    child_pid: libc::pid_t,
}

impl PtySession {
    /// Spawn `shell` attached to a real controlling pseudoterminal.
    pub fn spawn(shell: &str, rows: u16, cols: u16) -> io::Result<Self> {
        let mut master: RawFd = -1;
        let mut slave: RawFd = -1;
        let mut ws = libc::winsize {
            ws_row: rows.max(1),
            ws_col: cols.max(1),
            ws_xpixel: 0,
            ws_ypixel: 0,
        };

        let rc = unsafe {
            libc::openpty(
                &mut master,
                &mut slave,
                ptr::null_mut(),
                ptr::null_mut(),
                &mut ws,
            )
        };
        if rc != 0 {
            return Err(io::Error::last_os_error());
        }

        let shell_c = CString::new(shell)
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "invalid shell path"))?;
        let pid = unsafe { libc::fork() };
        if pid < 0 {
            let err = io::Error::last_os_error();
            unsafe {
                libc::close(master);
                libc::close(slave);
            }
            return Err(err);
        }

        if pid == 0 {
            // Child process: attach slave PTY as controlling terminal & exec shell.
            unsafe {
                libc::close(master);
                if libc::setsid() < 0 {
                    libc::_exit(127);
                }
                if libc::ioctl(slave, libc::TIOCSCTTY as _, 0) < 0 {
                    libc::_exit(127);
                }
                libc::dup2(slave, libc::STDIN_FILENO);
                libc::dup2(slave, libc::STDOUT_FILENO);
                libc::dup2(slave, libc::STDERR_FILENO);
                if slave > 2 {
                    libc::close(slave);
                }
                let env_term = CString::new("TERM=xterm-256color").unwrap();
                libc::putenv(env_term.into_raw());
                let argv = [shell_c.as_ptr(), ptr::null()];
                libc::execvp(shell_c.as_ptr(), argv.as_ptr());
                libc::_exit(127);
            }
        }

        // Parent process: close slave end, keep master non-blocking for UI polling.
        unsafe {
            libc::close(slave);
            let flags = libc::fcntl(master, libc::F_GETFL);
            if flags >= 0 {
                libc::fcntl(master, libc::F_SETFL, flags | libc::O_NONBLOCK);
            }
        }

        Ok(Self {
            master_fd: master,
            child_pid: pid,
        })
    }

    pub fn master_fd(&self) -> RawFd {
        self.master_fd
    }

    pub fn child_pid(&self) -> libc::pid_t {
        self.child_pid
    }

    pub fn write_bytes(&self, data: &[u8]) -> io::Result<usize> {
        let n = unsafe { libc::write(self.master_fd, data.as_ptr().cast(), data.len()) };
        if n < 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(n as usize)
        }
    }

    pub fn read_available(&self, buf: &mut [u8]) -> io::Result<usize> {
        let n = unsafe { libc::read(self.master_fd, buf.as_mut_ptr().cast(), buf.len()) };
        if n < 0 {
            let err = io::Error::last_os_error();
            if err.kind() == io::ErrorKind::WouldBlock {
                return Ok(0);
            }
            Err(err)
        } else {
            Ok(n as usize)
        }
    }

    pub fn resize(&self, rows: u16, cols: u16) -> io::Result<()> {
        let ws = libc::winsize {
            ws_row: rows.max(1),
            ws_col: cols.max(1),
            ws_xpixel: 0,
            ws_ypixel: 0,
        };
        let rc = unsafe { libc::ioctl(self.master_fd, libc::TIOCSWINSZ as _, &ws) };
        if rc != 0 {
            Err(io::Error::last_os_error())
        } else {
            Ok(())
        }
    }

    /// Return `Some(exit_status)` if the child shell has exited, else `None`.
    pub fn try_wait(&self) -> Option<i32> {
        let mut status: i32 = 0;
        let res = unsafe { libc::waitpid(self.child_pid, &mut status, libc::WNOHANG) };
        if res == self.child_pid {
            Some(status)
        } else {
            None
        }
    }

    pub fn terminate(&mut self) {
        if self.child_pid > 0 {
            unsafe {
                libc::kill(self.child_pid, libc::SIGHUP);
                let mut status: i32 = 0;
                if libc::waitpid(self.child_pid, &mut status, libc::WNOHANG) == 0 {
                    libc::kill(self.child_pid, libc::SIGTERM);
                    libc::waitpid(self.child_pid, &mut status, 0);
                }
            }
            self.child_pid = -1;
        }
        if self.master_fd >= 0 {
            unsafe {
                libc::close(self.master_fd);
            }
            self.master_fd = -1;
        }
    }
}

impl Drop for PtySession {
    fn drop(&mut self) {
        self.terminate();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::thread;
    use std::time::{Duration, Instant};

    #[test]
    fn real_pty_executes_interactive_shell_and_resizes() {
        let mut pty = PtySession::spawn("/bin/sh", 24, 80).expect("spawn real PTY");
        pty.resize(40, 120).expect("resize TIOCSWINSZ");
        pty.write_bytes(b"echo SUBSONIC_PTY_OK\nexit\n")
            .expect("write to PTY master");

        let mut collected = Vec::new();
        let mut chunk = [0u8; 1024];
        let deadline = Instant::now() + Duration::from_secs(3);
        while Instant::now() < deadline {
            match pty.read_available(&mut chunk) {
                Ok(n) if n > 0 => collected.extend_from_slice(&chunk[..n]),
                _ => {
                    if pty.try_wait().is_some() {
                        break;
                    }
                    thread::sleep(Duration::from_millis(15));
                }
            }
            if String::from_utf8_lossy(&collected).contains("SUBSONIC_PTY_OK") {
                break;
            }
        }
        pty.terminate();

        let output = String::from_utf8_lossy(&collected);
        assert!(
            output.contains("SUBSONIC_PTY_OK"),
            "expected PTY output to contain marker, got: {output:?}"
        );
    }
}
