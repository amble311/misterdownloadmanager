//! Running downloads with the engine, and the parsing of the network options.

use std::io::{IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use mdm_engine::download::{ConnStatus, MAX_CONNECTIONS_UNLOCKED, State};
use mdm_engine::state::state_path;
use mdm_engine::{Destination, DnsChoice, Download, Options, Proxy, Request, Route, Snapshot};
use reqwest::header::{COOKIE, HeaderMap, HeaderName, REFERER, USER_AGENT};
use serde_json::json;
use url::Url;

use crate::store::{self, Record, Status, Store};
use crate::util::{human_size, now, parse_rate, println_json};

/// Where a command's progress goes and where the list lives.
pub struct Ctx<'a> {
    pub dir: &'a Path,
    pub json: bool,
}

/// The proxy used when neither the command line nor the saved settings choose one: follow the
/// system's proxy settings (`HTTP_PROXY`/`HTTPS_PROXY`/`ALL_PROXY`/`NO_PROXY` on Linux and macOS,
/// Windows' own proxy settings on Windows).
pub const DEFAULT_PROXY: &str = "system";

/// Whether this process paused a download (Ctrl+C or `mdm pause`).
static PAUSED: AtomicBool = AtomicBool::new(false);

/// Whether this process paused a download.
pub fn was_paused() -> bool {
    PAUSED.load(Ordering::Relaxed)
}

/// How a download ended, as the caller sequences URLs by.
pub enum Ending {
    Done,
    /// The user paused it (Ctrl+C or `mdm pause`): stop the rest of this run.
    Paused,
    Failed,
}

/// The proxy argument: no password on the command line; the user name goes in the address
/// (`socks5://ann@host:1080`) and the password in `MDM_PROXY_PASSWORD`.
pub fn parse_proxy(s: &str) -> Result<Proxy, String> {
    proxy_arg(s, std::env::var("MDM_PROXY_PASSWORD").ok())
}

fn proxy_arg(s: &str, password: Option<String>) -> Result<Proxy, String> {
    let s = s.trim();
    match s.to_ascii_lowercase().as_str() {
        "none" | "direct" => return Ok(Proxy::Direct),
        "system" => return Ok(Proxy::System),
        _ => {}
    }
    let typed = if s.contains("://") {
        s.to_owned()
    } else {
        format!("http://{s}")
    };
    let mut u = url::Url::parse(&typed).map_err(|e| format!("{s:?}: {e}"))?;
    let scheme = u.scheme().to_owned();
    if !matches!(
        scheme.as_str(),
        "http" | "https" | "socks5" | "socks5h" | "socks4" | "socks4a"
    ) {
        return Err(format!(
            "{scheme}:// is not a proxy's: none, system, or http://, https://, socks5://, socks5h://, socks4://, socks4a://"
        ));
    }
    if u.host_str().is_none_or(str::is_empty) {
        return Err(format!("{s:?}: no proxy server in it"));
    }
    if u.password().is_some() {
        return Err(
            "a password on the command line can be read by other programs: give the user name in the address (socks5://ann@host:1080) and the password in the MDM_PROXY_PASSWORD environment variable"
                .into(),
        );
    }
    let decode = |s: &str| {
        let mut out = Vec::new();
        let b = s.as_bytes();
        let mut i = 0;
        while i < b.len() {
            match (b[i], b.get(i + 1..i + 3)) {
                (b'%', Some(hex))
                    if std::str::from_utf8(hex)
                        .is_ok_and(|h| u8::from_str_radix(h, 16).is_ok()) =>
                {
                    out.push(
                        u8::from_str_radix(std::str::from_utf8(hex).unwrap_or("0"), 16)
                            .unwrap_or(0),
                    );
                    i += 3;
                }
                (c, _) => {
                    out.push(c);
                    i += 1;
                }
            }
        }
        String::from_utf8_lossy(&out).into_owned()
    };
    let login =
        (!u.username().is_empty()).then(|| (decode(u.username()), password.unwrap_or_default()));
    let _ = u.set_username("");
    Ok(Proxy::Manual {
        url: u.as_str().trim_end_matches('/').to_owned(),
        login,
        http: true,
        https: true,
    })
}

/// The DNS argument: "system"; a service and its mode ("cloudflare-https", "quad9-tls",
/// "google-plain", "adguard-https", "nextdns-tls"); DNS servers' addresses
/// ("9.9.9.9,149.112.112.112"); or a DNS-over-HTTPS address.
pub fn parse_dns(s: &str) -> Result<DnsChoice, String> {
    use mdm_engine::dns::{Dns, Mode, Preset, parse_servers};
    let s = s.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("system") {
        return Ok(DnsChoice::default());
    }
    if s.starts_with("https://") {
        return Ok(DnsChoice {
            dns: Dns::Https {
                url: s.to_owned(),
                bootstrap: Vec::new(),
            },
            fallback: false,
            label: s.to_owned(),
        });
    }
    if let Some((id, how)) = s.rsplit_once('-')
        && let Some(p) = Preset::by_id(&id.to_ascii_lowercase())
    {
        let mode = match how.to_ascii_lowercase().as_str() {
            "plain" => Mode::Plain,
            "tls" => Mode::Tls,
            "https" => Mode::Https,
            _ => return Err(format!("`{how}`: plain, tls or https")),
        };
        if !p.offers(mode) {
            return Err(format!("{} isn't offered as {how}", p.name));
        }
        return Ok(p.choice(mode, "", false, format!("{} ({how})", p.name)));
    }
    let servers = parse_servers(s, 53).map_err(|bad| {
        format!("`{bad}`: not a DNS server's address, a service or an https:// address")
    })?;
    Ok(DnsChoice {
        dns: Dns::Plain(servers),
        fallback: false,
        label: s.to_owned(),
    })
}

/// Clap validators that keep the argument text (the record stores it for `resume`).
pub fn validate_proxy(s: &str) -> Result<String, String> {
    parse_proxy(s).map(|_| s.to_owned())
}

pub fn validate_dns(s: &str) -> Result<String, String> {
    parse_dns(s).map(|_| s.to_owned())
}

pub fn validate_checksum(s: &str) -> Result<String, String> {
    mdm_engine::verify::Hash::parse(s.trim())
        .map(|_| s.to_owned())
        .ok_or_else(|| "not a checksum (hex MD5, SHA-1, SHA-256, SHA-512 or CRC32)".into())
}

pub fn validate_rate(s: &str) -> Result<String, String> {
    parse_rate(s).map(|_| s.to_owned())
}

/// The Cookie argument; `-` reads it from standard input.
pub fn read_cookie(cookie: Option<String>, mut stdin: impl Read) -> Result<Option<String>> {
    match cookie.as_deref() {
        Some("-") => {
            let mut buf = String::new();
            stdin
                .read_to_string(&mut buf)
                .context("reading the cookie from standard input")?;
            let trimmed = buf.trim().to_owned();
            Ok((!trimmed.is_empty()).then_some(trimmed))
        }
        _ => Ok(cookie.filter(|c| !c.trim().is_empty())),
    }
}

fn parse_headers(raw: &[String]) -> Result<HeaderMap> {
    let mut headers = HeaderMap::new();
    for h in raw {
        let (k, v) = h
            .split_once(':')
            .with_context(|| format!("header `{h}` needs `Name: value`"))?;
        headers.insert(
            HeaderName::try_from(k.trim())?,
            mdm_engine::header_value(v.trim())?,
        );
    }
    Ok(headers)
}

/// The request headers from the command's options.
pub fn build_headers(
    headers: &[String],
    referer: Option<String>,
    user_agent: Option<String>,
    cookie: Option<String>,
) -> Result<HeaderMap> {
    let mut map = parse_headers(headers)?;
    if let Some(r) = referer.filter(|s| !s.trim().is_empty()) {
        map.insert(REFERER, mdm_engine::header_value(r.trim())?);
    }
    if let Some(ua) = user_agent.filter(|s| !s.trim().is_empty()) {
        map.insert(USER_AGENT, mdm_engine::header_value(ua.trim())?);
    }
    if let Some(c) = cookie.filter(|s| !s.trim().is_empty()) {
        map.insert(COOKIE, mdm_engine::header_value(c.trim())?);
    }
    Ok(map)
}

/// The engine's options and request headers rebuilt from a stored record.
pub fn build_options(
    record: &Record,
    connections: Option<u32>,
    cookie: Option<String>,
) -> Result<(Options, HeaderMap)> {
    let proxy = match record.proxy.as_deref() {
        Some(s) => parse_proxy(s).map_err(anyhow::Error::msg)?,
        // No proxy recorded (an old record, or nothing chosen): follow the system's settings.
        None => Proxy::System,
    };
    let dns = match record.dns.as_deref() {
        Some(s) => parse_dns(s).map_err(anyhow::Error::msg)?,
        None => DnsChoice::default(),
    };
    let adapter = record.adapter.as_deref().unwrap_or("").trim();
    let route = if adapter.is_empty() || adapter.eq_ignore_ascii_case("any") {
        Route::Any
    } else {
        mdm_engine::net::route_for(adapter, &mdm_engine::net::adapters())
    };
    let checksum = match record.checksum.as_deref() {
        Some(text) => Some(
            mdm_engine::verify::Hash::parse(text.trim())
                .ok_or_else(|| anyhow::anyhow!("the stored checksum is unreadable: {text}"))?,
        ),
        None => None,
    };
    let mut mirrors = Vec::with_capacity(record.mirrors.len());
    for m in &record.mirrors {
        mirrors.push(
            Url::parse(m).with_context(|| format!("stored mirror address is unreadable: {m}"))?,
        );
    }
    let options = Options {
        max_connections: connections
            .unwrap_or(record.connections)
            .clamp(1, MAX_CONNECTIONS_UNLOCKED),
        agent_fallback: Some(mdm_engine::agent::IE11_USER_AGENT.to_owned()),
        own_agent: Some(mdm_engine::agent::OWN_USER_AGENT.to_owned()),
        host_limits: Some(Default::default()),
        proxy,
        dns,
        route,
        checksum,
        mirrors,
        speed_limit: record.speed_limit,
        ..Options::default()
    };
    let headers = build_headers(
        &record.headers,
        record.referer.clone(),
        record.user_agent.clone(),
        cookie,
    )?;
    Ok((options, headers))
}

fn is_active(state: State) -> bool {
    matches!(
        state,
        State::Probing | State::Downloading | State::Verifying | State::Merging | State::Completing
    )
}

fn update_progress(dir: &Path, id: u64, snapshot: &Snapshot) -> Result<()> {
    Store::update(dir, |store| {
        if let Some(record) = store.get_mut(id) {
            record.downloaded = snapshot.downloaded;
            record.size = snapshot.size;
            if let Some(file) = &snapshot.file {
                record.file = Some(file.to_string_lossy().into_owned());
                let state = state_path(file);
                if state.exists() {
                    record.state_file = Some(state.to_string_lossy().into_owned());
                }
            }
            record.updated_at = now();
        }
        Ok(())
    })
}

/// Watch a running download until it ends, keeping the list up to date and drawing the
/// progress on a terminal.
pub async fn drive(ctx: &Ctx<'_>, id: u64, dl: Download) -> Result<Ending> {
    let started = Instant::now();
    let initial = dl.snapshot();
    let mut start_url = initial.url.clone();
    let _ = start_url.set_password(None);
    crate::diag::record_ignored(
        ctx.dir,
        &crate::diag::Event::operation("download.start", format!("download #{id}"))
            .with_data(json!({ "id": id, "url": start_url.to_string() })),
    );
    let mut last = (Instant::now(), initial.downloaded);
    let mut speed = 0.0f64;
    let mut tick = tokio::time::interval(Duration::from_millis(250));
    tick.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let tty = std::io::stdout().is_terminal();
    let mut cancel_asked = false;

    loop {
        tokio::select! {
            _ = tick.tick() => {}
            _ = tokio::signal::ctrl_c() => {
                dl.cancel();
                if !cancel_asked {
                    cancel_asked = true;
                    crate::diag::record_ignored(
                        ctx.dir,
                        &crate::diag::Event::abort("download.cancel-requested", "Ctrl+C")
                            .with_data(json!({ "id": id, "source": "ctrl-c" })),
                    );
                    if !ctx.json && tty {
                        println!("\npausing…");
                    }
                }
            }
        }
        let marker = store::pause_marker(ctx.dir, id);
        if marker.exists() {
            let _ = std::fs::remove_file(&marker);
            dl.cancel();
            if !cancel_asked {
                cancel_asked = true;
                crate::diag::record_ignored(
                    ctx.dir,
                    &crate::diag::Event::abort("download.cancel-requested", "pause marker")
                        .with_data(json!({ "id": id, "source": "pause-marker" })),
                );
                if !ctx.json && tty {
                    println!("\npausing…");
                }
            }
        }
        let snapshot = dl.snapshot();
        let at = Instant::now();
        let dt = at.duration_since(last.0).as_secs_f64().max(1e-3);
        let instant = snapshot.downloaded.saturating_sub(last.1) as f64 / dt;
        speed = if speed == 0.0 {
            instant
        } else {
            0.7 * speed + 0.3 * instant
        };
        last = (at, snapshot.downloaded);
        update_progress(ctx.dir, id, &snapshot)?;
        let active = snapshot
            .connections
            .iter()
            .filter(|c| matches!(c.status, ConnStatus::Receiving))
            .count();
        if ctx.json {
            println_json(&json!({
                "event": "progress",
                "id": id,
                "downloaded": snapshot.downloaded,
                "size": snapshot.size,
                "speed": speed as u64,
                "connections": active,
                "segments": snapshot.segments.len(),
            }));
        } else if tty {
            let pct = snapshot.size.map_or(String::new(), |total| {
                let p = if total > 0 {
                    100.0 * snapshot.downloaded as f64 / total as f64
                } else {
                    0.0
                };
                format!("{p:5.1}% ")
            });
            print!(
                "\r{pct}{} / {}  {}/s  conns {active}  segs {}   ",
                human_size(snapshot.downloaded),
                snapshot.size.map_or_else(|| "?".to_owned(), human_size),
                human_size(speed as u64),
                snapshot.segments.len()
            );
            let _ = std::io::stdout().flush();
        }
        if !is_active(snapshot.state) {
            break;
        }
    }
    if !ctx.json && tty {
        println!();
    }
    let end = dl.snapshot();
    let end_file = end.file.clone();
    let out_file = end_file
        .as_ref()
        .map(|f| state_path(f))
        .filter(|p| p.exists());
    let out_file_text = out_file.as_ref().map(|p| p.to_string_lossy().into_owned());
    let secs = started.elapsed().as_secs_f64();

    match dl.wait().await {
        Ok(out) => {
            let path_text = out.path.to_string_lossy().into_owned();
            let size = out.size;
            Store::update(ctx.dir, |store| {
                if let Some(record) = store.get_mut(id) {
                    record.status = Status::Done;
                    record.pid = None;
                    record.downloaded = size;
                    record.size = Some(size);
                    record.file = Some(path_text.clone());
                    record.state_file = None;
                    record.error = None;
                    record.updated_at = now();
                }
                Ok(())
            })?;
            let warning = out.checksum_warning.map(|algo| {
                format!(
                    "the server's {} checksum didn't match; the file may still be fine (check it if it matters)",
                    algo.name()
                )
            });
            let unchecked = out.size_unchecked.then_some(
                "the server never said the file's size, so it couldn't be checked that all of it arrived",
            );
            if let Some(w) = &warning {
                crate::diag::record_ignored(
                    ctx.dir,
                    &crate::diag::Event::fallback("download.checksum-mismatch", w.clone())
                        .with_data(json!({ "id": id })),
                );
            }
            if let Some(u) = unchecked {
                crate::diag::record_ignored(
                    ctx.dir,
                    &crate::diag::Event::fallback("download.size-unchecked", u)
                        .with_data(json!({ "id": id })),
                );
            }
            crate::diag::record_ignored(
                ctx.dir,
                &crate::diag::Event::operation("download.done", format!("download #{id} done"))
                    .with_data(json!({
                        "id": id,
                        "size": size,
                        "seconds": secs,
                        "path": path_text,
                    })),
            );
            if ctx.json {
                let mut done = json!({
                    "event": "done",
                    "id": id,
                    "path": path_text,
                    "size": size,
                    "seconds": secs,
                });
                if let Some(w) = &warning {
                    done["warning"] = json!(w);
                }
                if let Some(u) = unchecked {
                    done["size_unchecked"] = json!(u);
                }
                println_json(&done);
            } else {
                println!(
                    "saved {} ({}) in {secs:.1}s",
                    out.path.display(),
                    human_size(size)
                );
                for w in warning.as_deref().into_iter().chain(unchecked) {
                    eprintln!("warning: {w}");
                }
            }
            Ok(Ending::Done)
        }
        Err(mdm_engine::Error::Cancelled) => {
            let downloaded = end.downloaded;
            let size = end.size;
            Store::update(ctx.dir, |store| {
                if let Some(record) = store.get_mut(id) {
                    record.status = Status::Paused;
                    record.pid = None;
                    record.downloaded = downloaded;
                    record.size = size;
                    if let Some(f) = &end_file {
                        record.file = Some(f.to_string_lossy().into_owned());
                    }
                    record.state_file = out_file_text;
                    record.error = None;
                    record.updated_at = now();
                }
                Ok(())
            })?;
            PAUSED.store(true, Ordering::Relaxed);
            crate::diag::record_ignored(
                ctx.dir,
                &crate::diag::Event::abort("download.paused", format!("download #{id} paused"))
                    .with_data(json!({ "id": id, "downloaded": downloaded, "size": size })),
            );
            if ctx.json {
                println_json(&json!({
                    "event": "paused",
                    "id": id,
                    "state": out_file.as_ref().map(|p| p.to_string_lossy().into_owned()),
                }));
            } else {
                println!("paused. continue with: mdm resume {id}");
            }
            Ok(Ending::Paused)
        }
        Err(error) => {
            let message = error.to_string();
            let downloaded = end.downloaded;
            let size = end.size;
            Store::update(ctx.dir, |store| {
                if let Some(record) = store.get_mut(id) {
                    record.status = Status::Failed;
                    record.pid = None;
                    record.downloaded = downloaded;
                    record.size = size;
                    if let Some(f) = &end_file {
                        record.file = Some(f.to_string_lossy().into_owned());
                    }
                    record.state_file = out_file_text;
                    record.error = Some(message.clone());
                    record.updated_at = now();
                }
                Ok(())
            })?;
            let mut url = end.url.clone();
            let _ = url.set_password(None);
            let path = end_file.as_ref().map(|f| f.to_string_lossy().into_owned());
            crate::errors::record_ignored(
                ctx.dir,
                &crate::errors::ErrorEntry::download(
                    id,
                    Some(url.to_string()),
                    path.clone(),
                    message.clone(),
                )
                .with_context(json!({
                    "downloaded": downloaded,
                    "size": size,
                    "connections": end.connections.len(),
                    "status": "failed",
                })),
            );
            crate::diag::record_ignored(
                ctx.dir,
                &crate::diag::Event::error("download.failed", message.clone()).with_data(json!({
                    "id": id,
                    "url": url.to_string(),
                    "path": path,
                    "downloaded": downloaded,
                    "size": size,
                    "status": "failed",
                })),
            );
            if ctx.json {
                println_json(&json!({
                    "event": "failed",
                    "id": id,
                    "error": message,
                }));
            } else {
                eprintln!("Error: download #{id} failed: {message}");
            }
            Ok(Ending::Failed)
        }
    }
}

/// Continue a recorded download from its state file (or start it again when no state is left).
pub async fn resume_one(
    ctx: &Ctx<'_>,
    id: u64,
    connections: Option<u32>,
    cookie: Option<String>,
) -> Result<Ending> {
    let store = Store::read(ctx.dir)?;
    let record = store
        .get(id)
        .ok_or_else(|| anyhow::anyhow!("no download with id {id}"))?
        .clone();
    match record.status {
        Status::Downloading => anyhow::bail!(
            "download #{id} is already running (pid {})",
            record.pid.map_or_else(|| "?".into(), |p| p.to_string())
        ),
        Status::Done => {
            if ctx.json {
                println_json(&json!({ "event": "already-done", "id": id }));
            } else {
                println!("Download #{id} is already complete.");
            }
            return Ok(Ending::Done);
        }
        Status::Paused | Status::Failed => {}
    }
    let (options, headers) = build_options(&record, connections, cookie)?;
    let saved = record
        .state_file
        .as_ref()
        .map(PathBuf::from)
        .filter(|p| p.exists());
    crate::diag::record_ignored(
        ctx.dir,
        &crate::diag::Event::operation("download.resume", format!("download #{id}"))
            .with_data(json!({ "id": id, "from_state": saved.is_some() })),
    );
    if saved.is_none() {
        crate::diag::record_ignored(
            ctx.dir,
            &crate::diag::Event::fallback(
                "download.restart",
                "no resume state left; starting over",
            )
            .with_data(json!({ "id": id })),
        );
    }
    let dl = if let Some(state_file) = &saved {
        Download::resume(state_file.clone(), headers, options)?
    } else {
        let url = Url::parse(&record.url)
            .with_context(|| format!("the stored address is unreadable: {}", record.url))?;
        let output = PathBuf::from(&record.output);
        let dest = if record.to_dir {
            Destination::Dir(output)
        } else {
            Destination::File(output)
        };
        Download::start(Request { url, headers, dest }, options)
    };
    Store::update(ctx.dir, |store| {
        if let Some(record) = store.get_mut(id) {
            record.status = Status::Downloading;
            record.pid = Some(std::process::id());
            record.error = None;
            record.updated_at = now();
        }
        Ok(())
    })?;
    drive(ctx, id, dl).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::Status;

    fn record(proxy: Option<&str>) -> Record {
        Record {
            id: 1,
            url: "https://example.com/file.bin".into(),
            output: "/tmp/file.bin".into(),
            to_dir: false,
            connections: 8,
            headers: Vec::new(),
            referer: None,
            user_agent: None,
            checksum: None,
            mirrors: Vec::new(),
            speed_limit: None,
            proxy: proxy.map(str::to_owned),
            dns: None,
            adapter: None,
            file: None,
            state_file: None,
            status: Status::Done,
            pid: None,
            downloaded: 0,
            size: None,
            error: None,
            created_at: 0,
            updated_at: 0,
        }
    }

    #[test]
    fn proxy_defaults_to_the_system_settings() {
        let (options, _) = build_options(&record(None), None, None).unwrap();
        assert_eq!(options.proxy, Proxy::System);
    }

    #[test]
    fn proxy_can_be_manual_or_off() {
        let (options, _) = build_options(&record(Some("none")), None, None).unwrap();
        assert_eq!(options.proxy, Proxy::Direct);
        let (options, _) = build_options(&record(Some("system")), None, None).unwrap();
        assert_eq!(options.proxy, Proxy::System);
        let (options, _) =
            build_options(&record(Some("http://127.0.0.1:3128")), None, None).unwrap();
        assert_eq!(
            options.proxy,
            Proxy::Manual {
                url: "http://127.0.0.1:3128".into(),
                login: None,
                http: true,
                https: true,
            }
        );
        let (options, _) =
            build_options(&record(Some("socks5://127.0.0.1:1080")), None, None).unwrap();
        assert_eq!(
            options.proxy,
            Proxy::Manual {
                url: "socks5://127.0.0.1:1080".into(),
                login: None,
                http: true,
                https: true,
            }
        );
    }

    #[test]
    fn proxy_login_takes_its_password_from_the_environment() {
        assert_eq!(
            proxy_arg("socks5://ann@127.0.0.1:1080", Some("secret".into())).unwrap(),
            Proxy::Manual {
                url: "socks5://127.0.0.1:1080".into(),
                login: Some(("ann".into(), "secret".into())),
                http: true,
                https: true,
            }
        );
    }

    #[test]
    fn proxy_address_without_scheme_is_http_and_passwords_are_refused() {
        assert_eq!(
            parse_proxy("127.0.0.1:3128").unwrap(),
            Proxy::Manual {
                url: "http://127.0.0.1:3128".into(),
                login: None,
                http: true,
                https: true,
            }
        );
        assert!(parse_proxy("http://user:pass@127.0.0.1:3128").is_err());
        assert!(parse_proxy("ftp://127.0.0.1:21").is_err());
    }
}
