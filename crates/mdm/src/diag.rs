//! Diagnostic event stream: key operations, external calls and failures, fallbacks, aborts and
//! crashes are appended as JSON lines to `diag.jsonl` in the data folder (rotated to
//! `diag.jsonl.1`), with the most recent events kept in memory for error reports.

use std::collections::VecDeque;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::util::now;

pub const DIAG_FILE: &str = "diag.jsonl";
/// Keep the stream bounded: when it reaches this size it is rotated to `diag.jsonl.1`.
const MAX_BYTES: u64 = 2 * 1024 * 1024;
/// How many recent events stay in memory for an error report's breadcrumbs.
const MEMORY_LIMIT: usize = 32;
/// How many breadcrumbs an error report carries.
pub const BREADCRUMB_LIMIT: usize = 20;

/// One diagnostic event.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub time: u64,
    /// "operation", "external", "retry", "fallback", "abort", "crash", "error" or "warning".
    pub kind: String,
    /// A short event name, e.g. "command.start" or "download.failed".
    pub event: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}

impl Event {
    fn new(kind: &str, event: &str, message: impl Into<String>) -> Self {
        Event {
            time: now(),
            kind: kind.into(),
            event: event.into(),
            message: Some(message.into()),
            data: None,
        }
    }

    pub fn operation(event: &str, message: impl Into<String>) -> Self {
        Event::new("operation", event, message)
    }

    #[allow(dead_code)]
    pub fn external(event: &str, message: impl Into<String>) -> Self {
        Event::new("external", event, message)
    }

    #[allow(dead_code)]
    pub fn retry(event: &str, message: impl Into<String>) -> Self {
        Event::new("retry", event, message)
    }

    pub fn fallback(event: &str, message: impl Into<String>) -> Self {
        Event::new("fallback", event, message)
    }

    pub fn abort(event: &str, message: impl Into<String>) -> Self {
        Event::new("abort", event, message)
    }

    pub fn crash(event: &str, message: impl Into<String>) -> Self {
        Event::new("crash", event, message)
    }

    pub fn error(event: &str, message: impl Into<String>) -> Self {
        Event::new("error", event, message)
    }

    pub fn warning(event: &str, message: impl Into<String>) -> Self {
        Event::new("warning", event, message)
    }

    pub fn with_data(mut self, data: Value) -> Self {
        self.data = Some(data);
        self
    }
}

/// The most recent events seen by this process, for error report breadcrumbs.
static RECENT: Mutex<VecDeque<Event>> = Mutex::new(VecDeque::new());

/// The stream's path in `dir`.
pub fn path(dir: &Path) -> PathBuf {
    dir.join(DIAG_FILE)
}

fn rotated(dir: &Path) -> PathBuf {
    dir.join(format!("{DIAG_FILE}.1"))
}

/// Append an event to the stream and keep it in memory; returns why it couldn't be written.
pub fn record(dir: &Path, event: &Event) -> std::io::Result<()> {
    let mut event = event.clone();
    event.message = event.message.as_deref().map(redact);
    if let Some(data) = &mut event.data {
        redact_json(data);
    }
    {
        let mut recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
        if recent.len() >= MEMORY_LIMIT {
            recent.pop_front();
        }
        recent.push_back(event.clone());
    }
    std::fs::create_dir_all(dir)?;
    let log = path(dir);
    if std::fs::metadata(&log)
        .map(|m| m.len() >= MAX_BYTES)
        .unwrap_or(false)
    {
        let old = rotated(dir);
        let _ = std::fs::remove_file(&old);
        let _ = std::fs::rename(&log, &old);
    }
    let mut line = serde_json::to_vec(&event).map_err(std::io::Error::other)?;
    line.push(b'\n');
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&log)?;
    file.write_all(&line)
}

/// [`record`], ignoring I/O errors: diagnostics must never fail the command itself.
pub fn record_ignored(dir: &Path, event: &Event) {
    let _ = record(dir, event);
}

/// The last `limit` events seen by this process.
pub fn recent(limit: usize) -> Vec<Event> {
    let recent = RECENT.lock().unwrap_or_else(|e| e.into_inner());
    let skip = recent.len().saturating_sub(limit);
    recent.iter().skip(skip).cloned().collect()
}

/// All recorded events, oldest first. Lines that don't read as an event are skipped.
pub fn read(dir: &Path) -> Vec<Event> {
    let mut events = Vec::new();
    for file in [rotated(dir), path(dir)] {
        let Ok(text) = std::fs::read_to_string(&file) else {
            continue;
        };
        for line in text.lines() {
            if line.trim().is_empty() {
                continue;
            }
            if let Ok(event) = serde_json::from_str::<Event>(line) {
                events.push(event);
            }
        }
    }
    events
}

/// The most recent events before an error: this process's memory if it has any, else the tail
/// of the stream on disk.
pub fn breadcrumbs(dir: &Path, limit: usize) -> Vec<Event> {
    if limit == 0 {
        return Vec::new();
    }
    let memory = recent(limit);
    if !memory.is_empty() {
        return memory;
    }
    let mut events = read(dir);
    if events.len() > limit {
        events = events.split_off(events.len() - limit);
    }
    events
}

/// Delete the recorded events (both the current stream and its backup).
pub fn clear(dir: &Path) -> std::io::Result<()> {
    for file in [path(dir), rotated(dir)] {
        match std::fs::remove_file(&file) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    Ok(())
}

/// Redact secrets (URL passwords, tokens, cookies, passwords) from text before it is stored.
pub fn redact(text: &str) -> String {
    let with_urls = redact_url_credentials(text);
    redact_sensitive(&with_urls)
}

/// Redact every string (and sensitive object key) in a JSON value in place.
pub fn redact_json(value: &mut Value) {
    match value {
        Value::String(text) => *text = redact(text),
        Value::Array(items) => {
            for item in items {
                redact_json(item);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                if is_sensitive_key(&key.to_ascii_lowercase()) {
                    *item = Value::String("***".into());
                } else {
                    redact_json(item);
                }
            }
        }
        _ => {}
    }
}

/// Replace a URL's password (`scheme://user:pass@host`) with `***`.
fn redact_url_credentials(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("://") {
        out.push_str(&rest[..at + 3]);
        rest = &rest[at + 3..];
        let end = rest
            .find(|c: char| matches!(c, '/' | '?' | '#' | '"' | '\'') || c.is_whitespace())
            .unwrap_or(rest.len());
        let authority = &rest[..end];
        if let Some(host_at) = authority.rfind('@') {
            let userinfo = &authority[..host_at];
            if let Some(colon) = userinfo.find(':') {
                out.push_str(&userinfo[..colon]);
                out.push_str(":***@");
                out.push_str(&authority[host_at + 1..]);
            } else {
                out.push_str(authority);
            }
        } else {
            out.push_str(authority);
        }
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn redact_sensitive(text: &str) -> String {
    text.split_inclusive('\n').map(redact_line).collect()
}

fn redact_line(line: &str) -> String {
    let bytes = line.as_bytes();
    let lower = line.to_ascii_lowercase();
    let mut out = String::with_capacity(line.len());
    let mut cursor = 0;
    let mut i = 0;
    while i < bytes.len() {
        let separator = bytes[i];
        if (separator == b'=' || separator == b':')
            && !(separator == b':' && bytes.get(i + 1) == Some(&b'/'))
        {
            let mut key_start = i;
            while key_start > cursor
                && (bytes[key_start - 1].is_ascii_alphanumeric()
                    || matches!(
                        bytes[key_start - 1],
                        b'_' | b'-' | b'.' | b'/' | b'"' | b'\''
                    ))
            {
                key_start -= 1;
            }
            let key = lower[key_start..i].trim_matches(|c| c == '"' || c == '\'');
            if is_sensitive_key(key) {
                let mut value_start = i + 1;
                while value_start < bytes.len() && matches!(bytes[value_start], b' ' | b'\t') {
                    value_start += 1;
                }
                let value_end = if separator == b':' {
                    bytes.len()
                } else {
                    let mut end = value_start;
                    while end < bytes.len()
                        && !matches!(
                            bytes[end],
                            b' ' | b'\t'
                                | b'&'
                                | b';'
                                | b','
                                | b')'
                                | b'}'
                                | b'"'
                                | b'\''
                                | b'\n'
                                | b'\r'
                        )
                    {
                        end += 1;
                    }
                    end
                };
                out.push_str(&line[cursor..value_start]);
                out.push_str("***");
                cursor = value_end;
                i = value_end;
                continue;
            }
        }
        i += 1;
    }
    out.push_str(&line[cursor..]);
    out
}

fn is_sensitive_key(key: &str) -> bool {
    const NEEDLES: [&str; 12] = [
        "password",
        "passwd",
        "pwd",
        "token",
        "secret",
        "cookie",
        "authorization",
        "api_key",
        "apikey",
        "api-key",
        "access_key",
        "session",
    ];
    NEEDLES.iter().any(|needle| key.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn redacts_passwords_tokens_and_cookies() {
        assert_eq!(
            redact("http://ann:secret@example.com/file.bin?user=1"),
            "http://ann:***@example.com/file.bin?user=1"
        );
        assert_eq!(
            redact("socks5://ann@127.0.0.1:1080"),
            "socks5://ann@127.0.0.1:1080"
        );
        assert_eq!(
            redact("MDM_PROXY_PASSWORD=hunter2 next=1"),
            "MDM_PROXY_PASSWORD=*** next=1"
        );
        assert_eq!(redact("Cookie: sid=abc; theme=dark"), "Cookie: ***");
        assert_eq!(
            redact("Authorization: Bearer abc.def"),
            "Authorization: ***"
        );
        assert_eq!(
            redact("https://x.test/a?token=abc&page=2"),
            "https://x.test/a?token=***&page=2"
        );
        assert_eq!(redact("connection refused"), "connection refused");
    }

    #[test]
    fn redacts_json_values_and_sensitive_keys() {
        let mut value = serde_json::json!({
            "url": "http://a:b@example.com/f",
            "token": "abc",
            "nested": { "password": "pw", "note": "Bearer x" },
            "list": ["secret=1"],
        });
        redact_json(&mut value);
        assert_eq!(value["url"], "http://a:***@example.com/f");
        assert_eq!(value["token"], "***");
        assert_eq!(value["nested"]["password"], "***");
        assert_eq!(value["list"][0], "secret=***");
    }

    #[test]
    fn records_reads_and_clears_events() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let one = Event::operation("command.start", "mdm get").with_data(serde_json::json!({
            "token": "abc",
        }));
        let two = Event::error("download.failed", "connection refused");
        record(dir, &one).unwrap();
        record(dir, &two).unwrap();
        let events = read(dir);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].event, "command.start");
        assert_eq!(events[0].data.as_ref().unwrap()["token"], "***");
        assert_eq!(events[1], two);
        assert!(recent(10).contains(&two));
        assert!(!breadcrumbs(dir, 5).is_empty());
        clear(dir).unwrap();
        assert!(read(dir).is_empty());
        clear(dir).unwrap();
    }

    #[test]
    fn rotation_keeps_the_previous_stream() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let first = Event::operation("one", "first");
        let second = Event::operation("two", "second");
        record(dir, &first).unwrap();
        // Force a rotation by lowering the limit through a direct append.
        let log = path(dir);
        let file = std::fs::OpenOptions::new().append(true).open(&log).unwrap();
        file.set_len(MAX_BYTES).unwrap();
        drop(file);
        record(dir, &second).unwrap();
        assert!(rotated(dir).exists());
        let events = read(dir);
        assert!(events.iter().any(|e| e.event == "two"));
    }
}
