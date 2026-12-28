//! Small formatting and parsing helpers shared by the commands.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

/// Seconds since the Unix epoch.
pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// A byte count with its unit, e.g. `1.20 MB`.
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
    if bytes < 1024 {
        return format!("{bytes} B");
    }
    let mut value = bytes as f64;
    let mut unit = 0;
    while value >= 1024.0 && unit + 1 < UNITS.len() {
        value /= 1024.0;
        unit += 1;
    }
    if value >= 100.0 {
        format!("{value:.0} {}", UNITS[unit])
    } else if value >= 10.0 {
        format!("{value:.1} {}", UNITS[unit])
    } else {
        format!("{value:.2} {}", UNITS[unit])
    }
}

/// Completion percentage for the list: `100.0%` when done, `-` when the size is unknown.
pub fn percent(downloaded: u64, size: Option<u64>, done: bool) -> String {
    if done {
        return "100.0%".into();
    }
    match size {
        Some(total) if total > 0 => format!("{:.1}%", 100.0 * downloaded as f64 / total as f64),
        Some(_) => "0.0%".into(),
        None => "-".into(),
    }
}

/// A speed limit such as `500K`, `2M`, `1.5M/s` or `1048576` as bytes per second.
pub fn parse_rate(s: &str) -> Result<u64, String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        return Err("empty speed limit".into());
    }
    let lower = trimmed.to_ascii_lowercase();
    let core = lower.strip_suffix("/s").unwrap_or(&lower).trim();
    let split = core
        .find(|c: char| c.is_ascii_alphabetic())
        .unwrap_or(core.len());
    let (number, unit) = core.split_at(split);
    let value: f64 = number
        .trim()
        .parse()
        .map_err(|_| format!("`{trimmed}`: not a speed (for example 500K, 2M, 1.5M/s)"))?;
    if !value.is_finite() || value <= 0.0 {
        return Err(format!(
            "`{trimmed}`: the speed limit must be greater than 0"
        ));
    }
    let multiplier: u64 = match unit.trim() {
        "" | "b" | "bps" => 1,
        "k" | "kb" | "kib" => 1024,
        "m" | "mb" | "mib" => 1024 * 1024,
        "g" | "gb" | "gib" => 1024 * 1024 * 1024,
        other => return Err(format!("`{other}`: use B, K, M or G (optionally with /s)")),
    };
    let bytes = value * multiplier as f64;
    if bytes < 1.0 || bytes > u64::MAX as f64 {
        return Err(format!("`{trimmed}`: out of range"));
    }
    Ok(bytes as u64)
}

/// A Unix timestamp in the machine's local time.
pub fn fmt_time(secs: u64) -> String {
    let at = UNIX_EPOCH + Duration::from_secs(secs);
    chrono::DateTime::<chrono::Local>::from(at)
        .format("%Y-%m-%d %H:%M:%S")
        .to_string()
}

/// Keep the start and the end of a long string, with an ellipsis between them.
pub fn shorten(s: &str, max: usize) -> String {
    let count = s.chars().count();
    if count <= max || max < 2 {
        return s.to_owned();
    }
    let head_len = max / 2 - 1;
    let tail_len = max - head_len - 1;
    let head: String = s.chars().take(head_len).collect();
    let tail: String = s.chars().skip(count - tail_len).collect();
    format!("{head}…{tail}")
}

/// One compact JSON line on stdout, flushed at once (for scripts and pipes).
pub fn println_json(value: &serde_json::Value) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{value}");
    let _ = out.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_readable() {
        assert_eq!(human_size(0), "0 B");
        assert_eq!(human_size(1023), "1023 B");
        assert_eq!(human_size(1024), "1.00 KB");
        assert_eq!(human_size(1536), "1.50 KB");
        assert_eq!(human_size(10 * 1024 * 1024), "10.0 MB");
        assert_eq!(human_size(125 * 1024 * 1024), "125 MB");
    }

    #[test]
    fn percentages() {
        assert_eq!(percent(5, Some(10), false), "50.0%");
        assert_eq!(percent(5, None, false), "-");
        assert_eq!(percent(5, Some(10), true), "100.0%");
        assert_eq!(percent(0, Some(0), false), "0.0%");
    }

    #[test]
    fn rate_units() {
        assert_eq!(parse_rate("1000"), Ok(1000));
        assert_eq!(parse_rate("500K"), Ok(500 * 1024));
        assert_eq!(parse_rate("2M"), Ok(2 * 1024 * 1024));
        assert_eq!(parse_rate("1.5M/s"), Ok((1.5 * 1024.0 * 1024.0) as u64));
        assert_eq!(parse_rate("1G"), Ok(1024 * 1024 * 1024));
        assert!(parse_rate("0").is_err());
        assert!(parse_rate("fast").is_err());
        assert!(parse_rate("-1M").is_err());
        assert!(parse_rate("5X").is_err());
    }

    #[test]
    fn long_text_is_shortened() {
        assert_eq!(shorten("short", 10), "short");
        let out = shorten(&"a".repeat(100), 20);
        assert_eq!(out.chars().count(), 20);
        assert!(out.contains('…'));
    }
}
