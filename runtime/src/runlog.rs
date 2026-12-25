//! `<program>.log` (such as `z-rust.log`): the launcher's steps, what was started
//! and any crash, for a player to send. Each line is written at once, so the log
//! still says how far the launcher got when SDL or a driver kills the program
//! without a panic. Named after the program, so two ports in one folder keep
//! their own logs.

use std::io::Write;
use std::path::PathBuf;
use std::sync::{Mutex, OnceLock};

/// `<program>.log`.
pub fn file_name() -> String {
    format!("{}.log", crate::host::launcher::program_name())
}

/// The run before's log, `<program>-previous.log`, so starting again doesn't lose the one to send.
pub fn previous_file_name() -> String {
    format!("{}-previous.log", crate::host::launcher::program_name())
}

static LOG: Mutex<Option<std::fs::File>> = Mutex::new(None);
static PATH: OnceLock<PathBuf> = OnceLock::new();

fn open_in(folder: PathBuf) -> Option<(PathBuf, std::fs::File)> {
    let path = folder.join(file_name());
    if path.is_file() {
        let _ = std::fs::rename(&path, folder.join(previous_file_name()));
    }
    std::fs::File::create(&path).ok().map(|file| (path, file))
}

/// Starts the log beside the program, as the settings are, else in `fallback`.
pub fn start(title: &str, version: &str, fallback: impl FnOnce() -> Option<PathBuf>) {
    let opened = crate::host::launcher::files_folder().and_then(open_in).or_else(|| fallback().and_then(open_in));
    if let Some((path, file)) = opened {
        // A crash report goes to this log too: its handler can't open files.
        if let Ok(crash) = std::fs::OpenOptions::new().append(true).open(&path) {
            crate::sys::crash_log(crash);
        }
        let _ = PATH.set(path);
        *LOG.lock().unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(file);
    }
    line(&format!("{title} {version}, on {} {}", std::env::consts::OS, std::env::consts::ARCH));
}

/// How long a line waits for another thread's to be written.
const PATIENCE: std::time::Duration = std::time::Duration::from_millis(50);

/// Adds a line. Waits a moment for a line another thread is writing (it was left out
/// before 2026-12-23), but never for good, so the panic hook can use it: a panic in
/// the middle of a line holds the log on its own thread.
pub fn line(text: &str) {
    write_line(&LOG, text);
}

fn write_line(log: &Mutex<Option<std::fs::File>>, text: &str) {
    let start = std::time::Instant::now();
    let mut log = loop {
        match log.try_lock() {
            Ok(log) => break log,
            Err(std::sync::TryLockError::Poisoned(poisoned)) => break poisoned.into_inner(),
            Err(std::sync::TryLockError::WouldBlock) if start.elapsed() < PATIENCE => {
                std::thread::sleep(std::time::Duration::from_micros(200));
            }
            Err(std::sync::TryLockError::WouldBlock) => return,
        }
    };
    if let Some(file) = log.as_mut() {
        let _ = file.write_all(format!("{text}\n").as_bytes());
    }
}

/// Prints a line and adds it to the log too, for what a player's log should tell, such as who
/// draws the 3D.
pub fn say(text: &str) {
    println!("{text}");
    line(text);
}

pub fn path() -> Option<PathBuf> {
    PATH.get().cloned()
}

/// A scripted or headless run must never wait on a message box.
pub fn automated() -> bool {
    std::env::var("RECOMP_SCRIPT").is_ok_and(|script| !script.trim().is_empty()) || std::env::var_os("RECOMP_HEADLESS").is_some()
}

#[cfg(test)]
mod tests {
    use super::write_line;
    use std::sync::Mutex;
    use std::time::{Duration, Instant};

    #[test]
    fn a_line_written_while_another_thread_writes_is_kept() {
        let path = std::env::temp_dir().join(format!("runlog-{}.log", std::process::id()));
        let log = Mutex::new(std::fs::File::create(&path).ok());
        let (held, ready) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let _writing = log.lock().unwrap();
                held.send(()).unwrap();
                std::thread::sleep(Duration::from_millis(5));
            });
            ready.recv().unwrap();
            write_line(&log, "kept");
        });
        let written = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(written, "kept\n");
    }

    #[test]
    fn a_log_its_own_thread_holds_is_given_up_soon() {
        // As a panic in the middle of a line: the hook logs the panic on that thread.
        let log = Mutex::new(None);
        let _writing = log.lock().unwrap();
        let before = Instant::now();
        write_line(&log, "lost");
        assert!(before.elapsed() < Duration::from_secs(1));
    }
}
