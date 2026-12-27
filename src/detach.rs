//! Started from a terminal, the player goes to the background: it starts
//! itself again as a process of its own session (no SIGHUP when the
//! terminal closes; stdin from /dev/null, stdout and stderr into a log
//! file) and the terminal's prompt comes back. `--foreground` (`-F`) keeps
//! it attached, as before. Not from a terminal (a desktop entry, a file
//! manager - the AppImage too, from one) it simply runs; the AppImage
//! started from a terminal goes to the background as the binary does.
//!
//! The start is not lost silently: the parent waits up to two seconds for
//! the child's word that its window is up (over a pipe); a child that ends
//! before that - no display, say - has its log's last lines printed by the
//! parent, which exits 1; one still starting after two seconds goes on, the
//! parent says so and exits 0 (whether it came up is in the log).
//!
//! Windows and macOS: on Windows nothing is done here (a GUI program,
//! attached to the terminal it was started in for what it says); macOS as
//! Linux, its log in ~/Library/Caches.

use std::path::PathBuf;

/// What the process is to do.
pub enum Start {
    /// Run the player here.
    Run,
    /// End with this exit code (the player runs in the background, or its
    /// start failed and was said).
    Exit(i32),
}

/// The child's mark (set by the parent; never by hand).
pub const CHILD: &str = "AXROSS_AMP_DETACHED";
/// The pipe's end the child writes "ok" to once its window is up.
#[cfg_attr(not(unix), allow(dead_code))]
pub(crate) const READY_FD: &str = "AXROSS_AMP_READY_FD";

/// Where a detached player writes what it says: `~/.cache/axross-amp/
/// detached.log` (macOS: `~/Library/Caches/axross-amp/detached.log`; or
/// a folder of the user's own in the temporary directory).
pub fn log_path() -> PathBuf {
    // (no cache folder: the user's own under the temporary one - a log in
    // a shared one could be a link another user put there)
    dirs::cache_dir()
        .map_or_else(
            || crate::private_dir::private_temp("axross-amp"),
            |d| d.join("axross-amp"),
        )
        .join("detached.log")
}

/// Whether this process is the detached child.
pub fn is_child() -> bool {
    std::env::var_os(CHILD).is_some()
}

/// The options that keep a start in the terminal: --foreground / -F, and
/// --debug, which writes the log to the terminal too.
pub const STAY: &[&str] = &["--foreground", "-F", "--debug"];

/// Whether `args` ask to stay in the terminal ([`STAY`]).
pub fn stays(args: &[String]) -> bool {
    args.iter()
        .take_while(|a| *a != "--")
        .any(|a| STAY.contains(&a.as_str()))
}

/// Whether a start with `args` goes to the background: on Unix, from a
/// terminal (stdin, stdout or stderr one; AXROSS_AMP_ASSUME_TTY in the
/// tests), not with --foreground / -F / --debug, not as the child itself.
pub fn wanted(args: &[String]) -> bool {
    use std::io::IsTerminal;
    if !cfg!(unix) || is_child() {
        return false;
    }
    if stays(args) {
        return false;
    }
    std::env::var_os("AXROSS_AMP_ASSUME_TTY").is_some()
        || std::io::stdin().is_terminal()
        || std::io::stdout().is_terminal()
        || std::io::stderr().is_terminal()
}

/// The child: its window is up - the parent may go.
pub fn signal_ready() {
    #[cfg(unix)]
    if let Some(fd) = std::env::var(READY_FD)
        .ok()
        .and_then(|v| v.parse::<i32>().ok())
    {
        use std::io::Write;
        use std::os::fd::FromRawFd;
        // (once: the variable taken away, the pipe's end closed after)
        // SAFETY: the parent made this descriptor for this process alone
        // (the pipe's write end, kept open across exec) and nothing else in
        // it uses that number; it is read once and closed here.
        unsafe { std::env::remove_var(READY_FD) };
        let mut pipe = unsafe { std::fs::File::from_raw_fd(fd) };
        let _ = pipe.write_all(b"ok\n");
    }
}

/// The parent: start the player again in the background with `args` (as
/// they came: bytes that are no UTF-8 too) and wait for its word (see the
/// module's text).
#[cfg(unix)]
pub fn spawn(args: &[std::ffi::OsString]) -> Start {
    use std::io::Read;
    use std::os::fd::AsRawFd;
    use std::os::unix::fs::OpenOptionsExt;
    use std::os::unix::process::CommandExt;
    let log = log_path();
    // (the user's own folder, the log only theirs, never through a link)
    let private = log
        .parent()
        .is_none_or(|dir| crate::private_dir::make_private_dir(dir).is_ok());
    let out = if private {
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW)
            .open(&log)
    } else {
        Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
    };
    let Ok(out) = out else {
        crate::say!(
            "{}",
            t!("cli.msg.log_unwritable", log = log.display().to_string())
        );
        return Start::Run;
    };
    let Ok(err) = out.try_clone() else {
        return Start::Run;
    };
    let Ok((mut reader, writer)) = std::io::pipe() else {
        return Start::Run;
    };
    let Ok(exe) = std::env::current_exe() else {
        return Start::Run;
    };
    let fd = writer.as_raw_fd();
    let mut command = std::process::Command::new(exe);
    command
        .args(args)
        .env(CHILD, "1")
        .env(READY_FD, fd.to_string())
        .stdin(std::process::Stdio::null())
        .stdout(out)
        .stderr(err);
    // SAFETY: between fork and exec only async-signal-safe calls: setsid
    // (a session of its own: no controlling terminal, no SIGHUP from it)
    // and fcntl (the pipe's write end kept open across exec).
    unsafe {
        command.pre_exec(move || {
            if libc::setsid() < 0 {
                return Err(std::io::Error::last_os_error());
            }
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags < 0 || libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    let child = command.spawn();
    // (the parent's own copy of the write end closed: the reader sees the
    // end when the child closes its own, or ends)
    drop(writer);
    let mut child = match child {
        Ok(c) => c,
        Err(e) => {
            crate::say!("{}", t!("cli.msg.background_failed", error = e.to_string()));
            return Start::Run;
        }
    };
    // its word, within two seconds
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut said = String::new();
        let _ = reader.read_to_string(&mut said);
        let _ = tx.send(said);
    });
    match rx.recv_timeout(std::time::Duration::from_secs(2)) {
        Ok(said) if said.starts_with("ok") => Start::Exit(0),
        Ok(_) => {
            // (it ended without its window: why, from its log)
            let _ = child.wait();
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            let tail: Vec<&str> = text.lines().rev().take(12).collect();
            crate::say!("{}", t!("cli.msg.start_failed"));
            for line in tail.into_iter().rev() {
                crate::say!("  {line}");
            }
            crate::say!(
                "{}",
                t!("cli.msg.start_failed_log", log = log.display().to_string())
            );
            Start::Exit(1)
        }
        // (still starting: it goes on; where it writes is said)
        Err(_) => {
            crate::say!(
                "{}",
                t!(
                    "cli.msg.starting_background",
                    log = log.display().to_string()
                )
            );
            Start::Exit(0)
        }
    }
}

#[cfg(not(unix))]
pub fn spawn(_args: &[std::ffi::OsString]) -> Start {
    Start::Run
}

/// What a program started with a [`ReadyPipe`] said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// Its window is up.
    Up,
    /// It ended (the pipe closed) without a word.
    Ended,
    /// Still starting when the wait was over.
    Starting,
}

/// The pipe a program started by this one says "ok" on once its window is
/// up ([`signal_ready`]): the updater's restart watches the new program's
/// start with it.
#[cfg(unix)]
pub struct ReadyPipe {
    reader: Option<std::io::PipeReader>,
    writer: Option<std::io::PipeWriter>,
}

/// A [`ReadyPipe`] for `command` (its write end kept open across exec,
/// named to it by [`READY_FD`]); None where there is none (not Unix).
#[cfg(unix)]
pub fn ready_pipe(command: &mut std::process::Command) -> Option<ReadyPipe> {
    use std::os::fd::AsRawFd;
    use std::os::unix::process::CommandExt;
    let (reader, writer) = std::io::pipe().ok()?;
    let fd = writer.as_raw_fd();
    // (marked as a detached child: it never goes to the background itself)
    command.env(READY_FD, fd.to_string()).env(CHILD, "1");
    // SAFETY: between fork and exec only fcntl, async-signal-safe (the
    // pipe's write end kept open across exec).
    unsafe {
        command.pre_exec(move || {
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags < 0 || libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
    Some(ReadyPipe {
        reader: Some(reader),
        writer: Some(writer),
    })
}

#[cfg(unix)]
impl ReadyPipe {
    /// The program is started: this one's copy of the write end goes (the
    /// reader sees the end when the program closes its own, or ends).
    pub fn spawned(&mut self) {
        self.writer = None;
    }

    /// Its word, waited for at most `wait`.
    pub fn wait(mut self, wait: std::time::Duration) -> Readiness {
        use std::io::BufRead;
        let Some(reader) = self.reader.take() else {
            return Readiness::Ended;
        };
        self.writer = None;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            // (its first line: the pipe may stay open after it)
            let mut said = String::new();
            let _ = std::io::BufReader::new(reader).read_line(&mut said);
            let _ = tx.send(said);
        });
        match rx.recv_timeout(wait) {
            Ok(said) if said.starts_with("ok") => Readiness::Up,
            Ok(_) => Readiness::Ended,
            Err(_) => Readiness::Starting,
        }
    }
}

#[cfg(not(unix))]
pub struct ReadyPipe;

#[cfg(not(unix))]
pub fn ready_pipe(_command: &mut std::process::Command) -> Option<ReadyPipe> {
    None
}

#[cfg(not(unix))]
impl ReadyPipe {
    pub fn spawned(&mut self) {}

    pub fn wait(self, _wait: std::time::Duration) -> Readiness {
        Readiness::Starting
    }
}

#[cfg(test)]
mod tests {
    use super::stays;

    fn args(s: &str) -> Vec<String> {
        s.split_whitespace().map(String::from).collect()
    }

    #[test]
    fn foreground_and_debug_stay_in_the_terminal() {
        assert!(stays(&args("--foreground a.flac")));
        assert!(stays(&args("-F")));
        assert!(stays(&args("--debug a.flac")));
        assert!(!stays(&args("a.flac --new-instance")));
        // (after `--` an argument is a file's name)
        assert!(!stays(&args("-- --debug")));
    }
}
