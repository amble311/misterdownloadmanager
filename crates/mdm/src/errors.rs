//! Error collection: failed downloads, command errors, argument errors and panics are appended
//! as JSON lines to `errors.log` in the data folder and read back with `mdm errors`.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::util::now;

pub const LOG_FILE: &str = "errors.log";
/// Keep the log bounded: when it reaches this size it is rotated to `errors.log.1` (one backup).
const MAX_BYTES: u64 = 2 * 1024 * 1024;

/// One collected error.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ErrorEntry {
    pub time: u64,
    /// "download", "command", "cli" or "panic".
    pub kind: String,
    pub message: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub id: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub backtrace: Option<String>,
}

impl ErrorEntry {
    fn new(kind: &str, message: impl Into<String>) -> Self {
        ErrorEntry {
            time: now(),
            kind: kind.into(),
            message: message.into(),
            id: None,
            command: None,
            url: None,
            path: None,
            location: None,
            backtrace: None,
        }
    }

    /// A command (or argument parsing) failed.
    pub fn command(command: &str, message: impl Into<String>) -> Self {
        ErrorEntry {
            command: Some(command.into()),
            ..ErrorEntry::new("command", message)
        }
    }

    /// A command's arguments were rejected by the parser.
    pub fn cli(message: impl Into<String>) -> Self {
        ErrorEntry::new("cli", message)
    }

    /// A download failed (its record in the download list is marked failed too).
    pub fn download(
        id: u64,
        url: Option<String>,
        path: Option<String>,
        message: impl Into<String>,
    ) -> Self {
        ErrorEntry {
            id: Some(id),
            url,
            path,
            ..ErrorEntry::new("download", message)
        }
    }

    /// The program panicked.
    pub fn panic(
        message: impl Into<String>,
        location: Option<String>,
        backtrace: Option<String>,
    ) -> Self {
        ErrorEntry {
            location,
            backtrace,
            ..ErrorEntry::new("panic", message)
        }
    }
}

/// The error log's path in `dir`.
pub fn path(dir: &Path) -> PathBuf {
    dir.join(LOG_FILE)
}

/// The previous log, kept when the current one is rotated.
fn rotated(dir: &Path) -> PathBuf {
    dir.join(format!("{LOG_FILE}.1"))
}

/// Append an error to the log; returns why it couldn't be written, if it couldn't.
pub fn record(dir: &Path, entry: &ErrorEntry) -> Result<()> {
    append(dir, entry, MAX_BYTES)
}

/// [`record`], ignoring I/O errors: collecting an error must never fail the command itself.
pub fn record_ignored(dir: &Path, entry: &ErrorEntry) {
    let _ = record(dir, entry);
}

fn append(dir: &Path, entry: &ErrorEntry, max_bytes: u64) -> Result<()> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("creating the data folder {}", dir.display()))?;
    let log = path(dir);
    if std::fs::metadata(&log)
        .map(|m| m.len() >= max_bytes)
        .unwrap_or(false)
    {
        let old = rotated(dir);
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(&log, &old);
    }
    let mut line = serde_json::to_vec(entry)?;
    line.push(b'\n');
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)
        .with_context(|| format!("opening {}", log.display()))?;
    file.write_all(&line)
        .with_context(|| format!("writing {}", log.display()))
}

/// All recorded errors, oldest first. Lines that don't read as an entry are skipped.
pub fn read(dir: &Path) -> Vec<ErrorEntry> {
    let mut entries = Vec::new();
    for file in [rotated(dir), path(dir)] {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<ErrorEntry>(line) {
                entries.push(entry);
            }
        }
    }
    entries
}

/// Delete the recorded errors (both the current log and its backup).
pub fn clear(dir: &Path) -> Result<()> {
    for file in [path(dir), rotated(dir)] {
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("removing {}", file.display())),
        }
    }
    Ok(())
}

/// Record panics in `dir` (when known) before printing the usual panic message.
pub fn install_panic_hook(dir: Option<PathBuf>) {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let message = panic_message(info);
        let location = info
            .location()
            .map(|l| format!("{}:{}:{}", l.file(), l.line(), l.column()));
        let backtrace = std::env::var("RUST_BACKTRACE")
            .ok()
            .filter(|v| v != "0")
            .map(|_| std::backtrace::Backtrace::force_capture().to_string());
        if let Some(dir) = &dir {
            record_ignored(dir, &ErrorEntry::panic(message, location, backtrace));
        }
        previous(info);
    }));
}

fn panic_message(info: &std::panic::PanicHookInfo<'_>) -> String {
    if let Some(s) = info.payload().downcast_ref::<&str>() {
        (*s).to_owned()
    } else if let Some(s) = info.payload().downcast_ref::<String>() {
        s.clone()
    } else {
        "panic (non-string payload)".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn records_reads_and_clears() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let one = ErrorEntry::download(
            1,
            Some("http://example.com/f".into()),
            Some("/tmp/f".into()),
            "connection refused",
        );
        let two = ErrorEntry::command("status", "no download with id 9");
        record(dir, &one).unwrap();
        record(dir, &two).unwrap();
        assert_eq!(read(dir), vec![one, two]);
        clear(dir).unwrap();
        assert!(read(dir).is_empty());
        // Clearing an empty or missing log is fine.
        clear(dir).unwrap();
    }

    #[test]
    fn rotation_keeps_the_previous_log_and_skips_bad_lines() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let first = ErrorEntry::command("one", "first");
        let second = ErrorEntry::command("two", "second");
        record(dir, &first).unwrap();
        append(dir, &second, 1).unwrap();
        assert!(rotated(dir).exists());
        assert_eq!(read(dir), vec![first.clone(), second.clone()]);

        let mut file = std::fs::OpenOptions::new()
            .append(true)
            .open(path(dir))
            .unwrap();
        writeln!(file, "not json").unwrap();
        drop(file);
        let third = ErrorEntry::panic("boom", Some("src/main.rs:1:2".into()), None);
        record(dir, &third).unwrap();
        assert_eq!(read(dir), vec![first, second, third]);
    }

    #[test]
    fn panic_hook_records_a_panic() {
        let dir = tempfile::tempdir().unwrap();
        let previous = std::panic::take_hook();
        install_panic_hook(Some(dir.path().to_path_buf()));
        let result = std::panic::catch_unwind(|| panic!("boom for the error log"));
        std::panic::set_hook(previous);
        assert!(result.is_err());
        let entries = read(dir.path());
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].kind, "panic");
        assert!(
            entries[0].message.contains("boom for the error log"),
            "{}",
            entries[0].message
        );
        assert!(entries[0].location.is_some());
    }
}
