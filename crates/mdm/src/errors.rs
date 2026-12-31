//! Error collection: failed downloads, command errors, argument errors and panics are written as
//! structured reports under `errors/` in the data folder and read back with `mdm errors`.
//!
//! Reports are deduplicated by signature (the same kind of error increments `count`), carry the
//! version, environment, working directory, context, backtrace and the diagnostic events before
//! the failure, are redacted before writing and are capped in number.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::diag;
use crate::util::now;

pub const REPORTS_DIR: &str = "errors";
/// Keep the reports bounded: the oldest report is dropped when this many exist.
const MAX_REPORTS: usize = 100;

/// The version and machine environment an error happened in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Environment {
    pub version: String,
    pub os: String,
    pub arch: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
}

impl Environment {
    pub fn current() -> Self {
        Environment {
            version: env!("CARGO_PKG_VERSION").into(),
            os: std::env::consts::OS.into(),
            arch: std::env::consts::ARCH.into(),
            cwd: std::env::current_dir()
                .ok()
                .map(|p| p.to_string_lossy().into_owned()),
        }
    }
}

/// One collected error report.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ErrorEntry {
    /// Last time this error happened.
    pub time: u64,
    /// First time this error happened.
    #[serde(default)]
    pub first_seen: u64,
    /// "download", "command", "cli" or "panic".
    pub kind: String,
    pub message: String,
    /// Signature grouping the same kind of error; repeated errors accumulate `count`.
    #[serde(default)]
    pub signature: String,
    #[serde(default = "default_count")]
    pub count: u64,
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
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub environment: Option<Environment>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub context: Option<Value>,
    /// The diagnostic events recorded before the error.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub breadcrumbs: Vec<diag::Event>,
}

fn default_count() -> u64 {
    1
}

impl ErrorEntry {
    fn new(kind: &str, message: impl Into<String>) -> Self {
        let time = now();
        ErrorEntry {
            time,
            first_seen: time,
            kind: kind.into(),
            message: message.into(),
            signature: String::new(),
            count: 1,
            id: None,
            command: None,
            url: None,
            path: None,
            location: None,
            backtrace: None,
            environment: None,
            context: None,
            breadcrumbs: Vec::new(),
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

    /// Attach structured context (command line, download state, ...).
    pub fn with_context(mut self, context: Value) -> Self {
        self.context = Some(context);
        self
    }

    /// Redact secrets, fill in signature/timestamps/environment/breadcrumbs.
    fn prepare(mut self, dir: &Path) -> Self {
        self.kind = diag::redact(&self.kind);
        self.message = diag::redact(&self.message);
        self.command = self.command.as_deref().map(diag::redact);
        self.url = self.url.as_deref().map(diag::redact);
        self.path = self.path.as_deref().map(diag::redact);
        self.location = self.location.as_deref().map(diag::redact);
        self.backtrace = self.backtrace.as_deref().map(diag::redact);
        if let Some(context) = &mut self.context {
            diag::redact_json(context);
        }
        if let Some(environment) = &mut self.environment {
            environment.cwd = environment.cwd.as_deref().map(diag::redact);
        }
        for breadcrumb in &mut self.breadcrumbs {
            breadcrumb.message = breadcrumb.message.as_deref().map(diag::redact);
            if let Some(data) = &mut breadcrumb.data {
                diag::redact_json(data);
            }
        }
        if self.signature.is_empty() {
            self.signature = signature_of(&self);
        }
        self.count = self.count.max(1);
        if self.time == 0 {
            self.time = now();
        }
        if self.first_seen == 0 {
            self.first_seen = self.time;
        }
        if self.environment.is_none() {
            self.environment = Some(Environment::current());
        }
        if self.breadcrumbs.is_empty() {
            self.breadcrumbs = diag::breadcrumbs(dir, diag::BREADCRUMB_LIMIT);
        }
        self
    }
}

/// A readable signature for grouping similar errors: kind, location and the message with digit
/// runs and whitespace normalized.
fn signature_of(entry: &ErrorEntry) -> String {
    let mut normalized = String::new();
    let mut in_digits = false;
    for ch in entry.message.trim().chars() {
        if ch.is_ascii_digit() {
            if !in_digits {
                normalized.push('#');
                in_digits = true;
            }
        } else {
            in_digits = false;
            normalized.push(ch.to_ascii_lowercase());
        }
    }
    let normalized = normalized.split_whitespace().collect::<Vec<_>>().join(" ");
    format!(
        "{}|{}|{}",
        entry.kind,
        entry.location.as_deref().unwrap_or(""),
        normalized
    )
}

/// The folder holding the error reports.
pub fn dir(data: &Path) -> PathBuf {
    data.join(REPORTS_DIR)
}

fn reports(data: &Path) -> Vec<(PathBuf, u64)> {
    let Ok(read) = std::fs::read_dir(dir(data)) else {
        return Vec::new();
    };
    let mut files: Vec<(PathBuf, u64)> = read
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json") && path.is_file())
        .map(|path| {
            let seq = path
                .file_name()
                .and_then(|name| name.to_string_lossy().split('-').next()?.parse().ok())
                .unwrap_or(0);
            (path, seq)
        })
        .collect();
    files.sort_by_key(|(_, seq)| *seq);
    files
}

/// Append an error report; returns why it couldn't be written, if it couldn't.
pub fn record(data: &Path, entry: &ErrorEntry) -> Result<()> {
    let entry = entry.clone().prepare(data);
    let folder = dir(data);
    std::fs::create_dir_all(&folder)
        .with_context(|| format!("creating the error reports folder {}", folder.display()))?;
    let hash = fnv1a_hex(&entry.signature);
    if let Some((path, mut old)) = existing(&folder, &hash) {
        old.count += entry.count;
        old.time = entry.time;
        old.message = entry.message;
        old.signature = entry.signature;
        old.id = entry.id.or(old.id);
        old.command = entry.command.or(old.command);
        old.url = entry.url.or(old.url);
        old.path = entry.path.or(old.path);
        old.location = entry.location.or(old.location);
        if entry.backtrace.is_some() {
            old.backtrace = entry.backtrace;
        }
        if entry.environment.is_some() {
            old.environment = entry.environment;
        }
        if entry.context.is_some() {
            old.context = entry.context;
        }
        if !entry.breadcrumbs.is_empty() {
            old.breadcrumbs = entry.breadcrumbs;
        }
        return write_report(&path, &old);
    }
    let existing_files = reports(data);
    for (old_path, _) in existing_files.iter().take(
        existing_files
            .len()
            .saturating_sub(MAX_REPORTS.saturating_sub(1)),
    ) {
        let _ = std::fs::remove_file(old_path);
    }
    let seq = existing_files
        .iter()
        .map(|(_, seq)| *seq)
        .max()
        .unwrap_or(0)
        + 1;
    let path = folder.join(format!("{seq:06}-{hash}.json"));
    write_report(&path, &entry)
}

/// [`record`], ignoring I/O errors: collecting an error must never fail the command itself.
pub fn record_ignored(data: &Path, entry: &ErrorEntry) {
    let _ = record(data, entry);
}

fn existing(folder: &Path, hash: &str) -> Option<(PathBuf, ErrorEntry)> {
    let suffix = format!("-{hash}.json");
    for path in reports_from(folder) {
        if path
            .file_name()
            .is_some_and(|name| name.to_string_lossy().ends_with(&suffix))
        {
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            if let Ok(entry) = serde_json::from_slice::<ErrorEntry>(&bytes) {
                return Some((path, entry));
            }
        }
    }
    None
}

fn reports_from(folder: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(folder) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = read
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "json") && path.is_file())
        .collect();
    files.sort();
    files
}

fn write_report(path: &Path, entry: &ErrorEntry) -> Result<()> {
    let bytes = serde_json::to_vec_pretty(entry)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "report.json".into());
    let tmp = path.with_file_name(format!("{name}.tmp.{}", std::process::id()));
    std::fs::write(&tmp, bytes).with_context(|| format!("writing {}", tmp.display()))?;
    if let Err(e) = std::fs::rename(&tmp, path) {
        // Windows refuses to replace an existing file with a rename.
        let _ = std::fs::remove_file(path);
        if let Err(e2) = std::fs::rename(&tmp, path) {
            let _ = std::fs::remove_file(&tmp);
            return Err(e2).with_context(|| format!("writing {}", path.display()));
        }
        let _ = e;
    }
    Ok(())
}

/// All recorded reports, oldest first. Files that don't read as a report are skipped.
pub fn read(data: &Path) -> Vec<ErrorEntry> {
    let mut entries = Vec::new();
    for path in reports_from(&dir(data)) {
        let Ok(bytes) = std::fs::read(&path) else {
            continue;
        };
        if let Ok(entry) = serde_json::from_slice::<ErrorEntry>(&bytes) {
            entries.push(entry);
        }
    }
    entries
}

/// Delete the recorded reports.
pub fn clear(data: &Path) -> Result<()> {
    let folder = dir(data);
    for path in reports_from(&folder) {
        std::fs::remove_file(&path).with_context(|| format!("removing {}", path.display()))?;
    }
    match std::fs::remove_dir(&folder) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        // Not empty (unexpected extra files): leave the folder.
        Err(_) => {}
    }
    // Clean up the legacy single-file log when present.
    for legacy in [data.join("errors.log"), data.join("errors.log.1")] {
        let _ = std::fs::remove_file(legacy);
    }
    Ok(())
}

fn fnv1a_hex(text: &str) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in text.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

/// Move entries from the legacy `errors.log` / `errors.log.1` files into reports, then remove
/// the legacy files. Malformed legacy lines are skipped. A legacy file is kept when writing a
/// report fails so nothing is lost.
pub fn migrate_legacy(data: &Path) {
    for file in [data.join("errors.log.1"), data.join("errors.log")] {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        let mut migrated = true;
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(entry) = serde_json::from_str::<ErrorEntry>(line)
                && record(data, &entry).is_err()
            {
                migrated = false;
            }
        }
        if migrated {
            let _ = std::fs::remove_file(&file);
        }
    }
}

/// Record panics in `data` (when known) before printing the usual panic message.
pub fn install_panic_hook(data: Option<PathBuf>) {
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
        if let Some(data) = &data {
            record_ignored(
                data,
                &ErrorEntry::panic(message.clone(), location.clone(), backtrace)
                    .with_context(json!({ "pid": std::process::id() })),
            );
            diag::record_ignored(
                data,
                &diag::Event::crash("panic", message).with_data(json!({
                    "location": location,
                    "pid": std::process::id(),
                })),
            );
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
        let entries = read(dir);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].kind, "download");
        assert_eq!(entries[0].id, Some(1));
        assert_eq!(entries[0].count, 1);
        assert!(!entries[0].signature.is_empty());
        let environment = entries[0].environment.as_ref().unwrap();
        assert_eq!(environment.version, env!("CARGO_PKG_VERSION"));
        assert_eq!(entries[1].kind, "command");
        assert_eq!(entries[1].command.as_deref(), Some("status"));
        clear(dir).unwrap();
        assert!(read(dir).is_empty());
        // Clearing an empty or missing set of reports is fine.
        clear(dir).unwrap();
    }

    #[test]
    fn dedupes_by_signature_and_counts() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        record(
            dir,
            &ErrorEntry::download(1, Some("http://a/f".into()), None, "connection refused"),
        )
        .unwrap();
        record(
            dir,
            &ErrorEntry::download(2, Some("http://b/f".into()), None, "connection refused"),
        )
        .unwrap();
        record(dir, &ErrorEntry::command("status", "no download with id 9")).unwrap();
        record(
            dir,
            &ErrorEntry::command("status", "no download with id 10"),
        )
        .unwrap();
        let entries = read(dir);
        assert_eq!(entries.len(), 2, "{entries:?}");
        assert_eq!(entries[0].kind, "download");
        assert_eq!(entries[0].count, 2);
        assert_eq!(entries[0].id, Some(2));
        assert_eq!(entries[1].kind, "command");
        assert_eq!(entries[1].count, 2);
    }

    #[test]
    fn redacts_before_writing() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        record(
            dir,
            &ErrorEntry::download(
                1,
                Some("http://ann:secret@example.com/f".into()),
                None,
                "failed with token=abc123",
            )
            .with_context(json!({ "password": "hunter2", "argv": ["mdm", "url?token=xyz"] })),
        )
        .unwrap();
        let text =
            std::fs::read_to_string(reports_from(&super::dir(dir)).into_iter().next().unwrap())
                .unwrap();
        assert!(!text.contains("secret"), "{text}");
        assert!(!text.contains("abc123"), "{text}");
        assert!(!text.contains("hunter2"), "{text}");
        assert!(!text.contains("xyz"), "{text}");
        assert!(text.contains("***"), "{text}");
    }

    #[test]
    fn caps_the_number_of_reports() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let labels: Vec<String> = (0..MAX_REPORTS + 5)
            .map(|i| {
                format!(
                    "{}{}",
                    char::from(b'a' + (i / 26) as u8),
                    char::from(b'a' + (i % 26) as u8)
                )
            })
            .collect();
        for label in &labels {
            record(
                dir,
                &ErrorEntry::command("cmd", format!("unique failure {label}")),
            )
            .unwrap();
        }
        let entries = read(dir);
        assert_eq!(entries.len(), MAX_REPORTS);
        assert!(
            entries[0].message.contains(&labels[5]),
            "{}",
            entries[0].message
        );
    }

    #[test]
    fn reports_carry_breadcrumbs() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        diag::record_ignored(dir, &diag::Event::operation("download.start", "started"));
        record(dir, &ErrorEntry::command("get", "failed")).unwrap();
        let entries = read(dir);
        assert_eq!(entries.len(), 1);
        assert!(entries[0].breadcrumbs.len() <= diag::BREADCRUMB_LIMIT);
        assert!(
            entries[0]
                .breadcrumbs
                .iter()
                .any(|event| event.event == "download.start")
        );
    }

    #[test]
    fn migrates_the_legacy_log() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path();
        let legacy = dir.join("errors.log");
        std::fs::write(
            &legacy,
            "{\"time\":100,\"kind\":\"download\",\"message\":\"timed out\",\"id\":2}\nnot json\n",
        )
        .unwrap();
        migrate_legacy(dir);
        assert!(!legacy.exists());
        let entries = read(dir);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].kind, "download");
        assert_eq!(entries[0].id, Some(2));
        assert_eq!(entries[0].message, "timed out");
        assert!(!entries[0].signature.is_empty());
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
        let events = diag::read(dir.path());
        assert!(events.iter().any(|e| e.kind == "crash"));
    }
}
