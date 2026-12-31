//! `mdm`: Mister Download Manager as a terminal-only, command-driven download tool.
//!
//! Everything runs in the terminal: `mdm get` downloads (segmented and resumable) and keeps a
//! persistent list in the data folder (`MDM_DATA_DIR`, else the system's data folder); `list`,
//! `status`, `pause`, `resume`, `remove`, `clean`, `config` and `info` manage it. No window, no
//! server and no daemon process are needed. The proxy follows the system's settings by default
//! and can be set by hand (`config --proxy ...` or `get --proxy ...`).

mod diag;
mod download;
mod errors;
mod store;
mod util;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use mdm_engine::download::MAX_CONNECTIONS_UNLOCKED;
use mdm_engine::{Destination, Download, Request};
use serde_json::json;
use url::Url;

use crate::download::{
    Ctx, DEFAULT_PROXY, Ending, build_headers, build_options, drive, read_cookie, resume_one,
};
use crate::store::{Config, Record, Status, Store};
use crate::util::{fmt_time, human_size, now, parse_rate, percent, println_json, shorten};

#[derive(Parser)]
#[command(
    name = "mdm",
    version,
    about = "Mister Download Manager — terminal downloader",
    long_about = "A terminal-only download manager: segmented, resumable downloads with a \
                  persistent list, progress, pause and resume, all driven by commands."
)]
struct Cli {
    /// Print machine-readable JSON: one object per line for downloads, one object for a question
    #[arg(long, global = true)]
    json: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

#[derive(Subcommand)]
// Parsed once per run: `get`'s options outweigh the others'.
#[allow(clippy::large_enum_variant)]
enum Cmd {
    /// Download one or more URLs (Ctrl+C pauses; continue later with `resume`)
    #[command(alias = "download", alias = "dl")]
    Get(GetArgs),
    /// List the recorded downloads
    #[command(alias = "ls")]
    List(ListArgs),
    /// Show one download's details
    #[command(alias = "show")]
    Status { id: u64 },
    /// Ask a running download to pause; its partial data and resume state are kept
    #[command(alias = "stop")]
    Pause {
        #[arg(required = true)]
        ids: Vec<u64>,
    },
    /// Continue paused or failed downloads from their saved state
    Resume(ResumeArgs),
    /// Remove downloads from the list
    #[command(alias = "rm")]
    Remove(RemoveArgs),
    /// Remove finished downloads from the list (with --all: every finished or failed one)
    Clean(CleanArgs),
    /// Show or change settings (the proxy follows the system's settings by default)
    #[command(alias = "settings")]
    Config(ConfigArgs),
    /// Show errors collected in the data folder: failed downloads, command errors and panics
    #[command(alias = "log")]
    Errors(ErrorsArgs),
    /// Show the data folder, the list file and the version
    Info,
}

impl Cmd {
    fn name(&self) -> &'static str {
        match self {
            Cmd::Get(_) => "get",
            Cmd::List(_) => "list",
            Cmd::Status { .. } => "status",
            Cmd::Pause { .. } => "pause",
            Cmd::Resume(_) => "resume",
            Cmd::Remove(_) => "remove",
            Cmd::Clean(_) => "clean",
            Cmd::Config(_) => "config",
            Cmd::Errors(_) => "errors",
            Cmd::Info => "info",
        }
    }
}

#[derive(Args)]
struct GetArgs {
    /// The address(es) to download (http, https or ftp)
    #[arg(required = true, value_name = "URL")]
    urls: Vec<Url>,
    /// Folder to save into (the server names the file), or a file path for one URL
    #[arg(short, long, value_name = "PATH")]
    output: Option<PathBuf>,
    /// Maximum simultaneous connections (1 to 128)
    #[arg(
        short = 'n',
        long,
        default_value_t = 8,
        value_parser = clap::value_parser!(u32).range(1..=MAX_CONNECTIONS_UNLOCKED as i64)
    )]
    connections: u32,
    /// Extra request header, e.g. "Referer: https://example.com/" (repeatable)
    #[arg(short = 'H', long = "header")]
    headers: Vec<String>,
    /// The page's address (Referer header), for links that need one
    #[arg(short = 'r', long = "referer", alias = "referrer")]
    referer: Option<String>,
    /// The User-Agent header to send
    #[arg(long = "user-agent", alias = "ua")]
    user_agent: Option<String>,
    /// The Cookie header to send; "-" reads it from standard input
    #[arg(long = "cookie", alias = "cookies")]
    cookie: Option<String>,
    /// Required hash of the finished file: hex MD5 / SHA-1 / SHA-256 / SHA-512 / CRC32, optionally
    /// named ("sha256:...")
    #[arg(long, value_parser = download::validate_checksum)]
    checksum: Option<String>,
    /// Another address of the same file (repeatable)
    #[arg(long = "mirror")]
    mirrors: Vec<Url>,
    /// Speed limit for this download, e.g. "500K", "2M", "1.5M/s"
    #[arg(long, value_parser = download::validate_rate)]
    limit: Option<String>,
    /// Proxy for this download: "none" (direct), "system" (follow the system's settings), or
    /// http:// / https:// / socks5:// / socks4:// (a login: socks5://ann@host:1080 with the
    /// password in MDM_PROXY_PASSWORD). Default: the `mdm config` setting, else "system"
    #[arg(long, value_parser = download::validate_proxy)]
    proxy: Option<String>,
    /// DNS: "system", "cloudflare-https", "quad9-tls", "google-plain", "adguard-https",
    /// "nextdns-tls", servers "9.9.9.9,149.112.112.112", or an https:// DoH address
    #[arg(long, value_parser = download::validate_dns)]
    dns: Option<String>,
    /// Network adapter every connection goes through: its name ("Ethernet", "wg0"), one of its
    /// addresses, or "any"
    #[arg(long)]
    adapter: Option<String>,
}

#[derive(Args)]
struct ListArgs {
    /// Only downloads in this state: downloading, paused, done or failed
    #[arg(short = 's', long)]
    status: Option<String>,
    /// Only downloads whose address or file path contains this text (any case)
    #[arg(long)]
    search: Option<String>,
}

#[derive(Args)]
struct ResumeArgs {
    /// A download id, or "all" for every paused or failed download
    target: String,
    /// Override the number of connections
    #[arg(
        short = 'n',
        long,
        value_parser = clap::value_parser!(u32).range(1..=MAX_CONNECTIONS_UNLOCKED as i64)
    )]
    connections: Option<u32>,
    /// The Cookie header to send again; "-" reads it from standard input
    #[arg(long = "cookie", alias = "cookies")]
    cookie: Option<String>,
}

#[derive(Args)]
struct RemoveArgs {
    #[arg(required = true)]
    ids: Vec<u64>,
    /// Also delete the downloaded file and any partial file / resume state
    #[arg(long)]
    delete: bool,
}

#[derive(Args)]
struct CleanArgs {
    /// Also remove failed downloads (not the ones still running)
    #[arg(long)]
    all: bool,
}

#[derive(Args)]
struct ErrorsArgs {
    /// Show at most this many recent errors (0 shows all)
    #[arg(short, long, default_value_t = 20)]
    limit: usize,
    /// Delete the recorded errors
    #[arg(long)]
    clear: bool,
}

#[derive(Args)]
struct ConfigArgs {
    /// Set the proxy: "system" (follow the system's settings), "none" (direct), or an address
    /// (http:// / https:// / socks5:// / socks4://; a login: socks5://ann@host:1080 with the
    /// password in MDM_PROXY_PASSWORD)
    #[arg(long, value_parser = download::validate_proxy, conflicts_with = "default")]
    proxy: Option<String>,
    /// Return the proxy to the default: follow the system's settings
    #[arg(long)]
    default: bool,
}

/// Whether the text is a download address, so `mdm <URL>` can be read as `mdm get <URL>`.
fn is_bare_url(text: &str) -> bool {
    text.contains("://") && url::Url::parse(text).is_ok_and(|url| mdm_engine::supported(&url))
}

/// Insert the `get` subcommand before a bare URL: `mdm URL ...` -> `mdm get URL ...`.
fn normalize_args(mut args: Vec<std::ffi::OsString>) -> Vec<std::ffi::OsString> {
    let mut index = 1;
    while index < args.len() {
        let text = args[index].to_string_lossy();
        if text.starts_with('-') {
            index += 1;
            continue;
        }
        if is_bare_url(&text) {
            args.insert(index, std::ffi::OsString::from("get"));
        }
        break;
    }
    args
}

fn main() -> ExitCode {
    let cli = match Cli::try_parse_from(normalize_args(std::env::args_os().collect())) {
        Ok(cli) => cli,
        Err(error) => {
            let code = error.exit_code();
            if code != 0
                && let Ok(data) = store::data_dir()
            {
                let _ = std::fs::create_dir_all(&data);
                let message = error.to_string();
                let argv: Vec<String> = std::env::args().collect();
                errors::record_ignored(
                    &data,
                    &errors::ErrorEntry::cli(message.clone()).with_context(json!({ "argv": argv })),
                );
                diag::record_ignored(
                    &data,
                    &diag::Event::error("cli.rejected", message).with_data(json!({ "argv": argv })),
                );
            }
            let _ = error.print();
            return ExitCode::from(code.clamp(0, 255) as u8);
        }
    };
    let json = cli.json;
    let command = cli.cmd.name();
    let data = store::data_dir().ok();
    if let Some(dir) = &data {
        let _ = std::fs::create_dir_all(dir);
        errors::migrate_legacy(dir);
        diag::record_ignored(
            dir,
            &diag::Event::operation("command.start", format!("mdm {command}"))
                .with_data(json!({ "command": command, "json": json })),
        );
    }
    errors::install_panic_hook(data.clone());
    match run(cli) {
        Ok(code) => {
            if let Some(dir) = &data {
                let outcome = if download::was_paused() {
                    "paused"
                } else if code == ExitCode::SUCCESS {
                    "ok"
                } else {
                    "failed"
                };
                diag::record_ignored(
                    dir,
                    &diag::Event::operation("command.finish", format!("mdm {command}"))
                        .with_data(json!({ "command": command, "outcome": outcome })),
                );
            }
            code
        }
        Err(error) => {
            let message = format!("{error:#}");
            if let Some(dir) = &data {
                let context = json!({
                    "argv": std::env::args().collect::<Vec<_>>(),
                    "json": json,
                    "data_dir": dir.to_string_lossy(),
                });
                errors::record_ignored(
                    dir,
                    &errors::ErrorEntry::command(command, message.clone()).with_context(context),
                );
                diag::record_ignored(
                    dir,
                    &diag::Event::error("command.failed", message.clone())
                        .with_data(json!({ "command": command })),
                );
            }
            if json {
                println_json(&json!({ "error": message }));
            } else {
                eprintln!("Error: {message}");
            }
            ExitCode::FAILURE
        }
    }
}

/// A paused download untouched for this long is cleaned up automatically on the next command.
const PAUSED_RETENTION_SECS: u64 = 7 * 24 * 60 * 60;

fn cleanup_expired_paused(data: &Path) {
    if let Err(error) = try_cleanup_expired_paused(data) {
        diag::record_ignored(
            data,
            &diag::Event::warning("cleanup.failed", format!("{error:#}")),
        );
    }
}

fn try_cleanup_expired_paused(data: &Path) -> Result<()> {
    let current = now();
    let store = Store::read(data)?;
    let needs_reconcile = store.downloads.iter().any(|record| {
        record.status == Status::Downloading && !record.pid.is_some_and(store::pid_alive)
    });
    let has_expired = store.downloads.iter().any(|record| {
        let last = record.updated_at.max(record.created_at);
        record.status == Status::Paused
            && last > 0
            && current.saturating_sub(last) >= PAUSED_RETENTION_SECS
    });
    if !needs_reconcile && !has_expired {
        return Ok(());
    }
    let mut expired = Vec::new();
    Store::update(data, |store| {
        store.reconcile();
        let mut kept = Vec::with_capacity(store.downloads.len());
        for record in store.downloads.drain(..) {
            let last = record.updated_at.max(record.created_at);
            if record.status == Status::Paused
                && last > 0
                && current.saturating_sub(last) >= PAUSED_RETENTION_SECS
            {
                expired.push(record);
            } else {
                kept.push(record);
            }
        }
        store.downloads = kept;
        Ok(())
    })?;
    for record in &expired {
        delete_files(data, record);
        let last = record.updated_at.max(record.created_at);
        let age_days = current.saturating_sub(last) / 86_400;
        diag::record_ignored(
            data,
            &diag::Event::operation(
                "cleanup.expired",
                format!(
                    "download #{} expired after {age_days} day(s) paused",
                    record.id
                ),
            )
            .with_data(json!({
                "id": record.id,
                "url": record.url,
                "path": record.file.clone().unwrap_or_else(|| record.output.clone()),
                "state_file": record.state_file,
                "age_days": age_days,
            })),
        );
    }
    Ok(())
}

fn run(cli: Cli) -> Result<ExitCode> {
    let json = cli.json;
    let data = store::data_dir()?;
    std::fs::create_dir_all(&data)
        .with_context(|| format!("creating the data folder {}", data.display()))?;
    cleanup_expired_paused(&data);
    match cli.cmd {
        Cmd::Get(args) => cmd_get(&data, args, json),
        Cmd::List(args) => cmd_list(&data, args, json),
        Cmd::Status { id } => cmd_status(&data, id, json),
        Cmd::Pause { ids } => cmd_pause(&data, ids, json),
        Cmd::Resume(args) => cmd_resume(&data, args, json),
        Cmd::Remove(args) => cmd_remove(&data, args, json),
        Cmd::Clean(args) => cmd_clean(&data, args, json),
        Cmd::Config(args) => cmd_config(&data, args, json),
        Cmd::Errors(args) => cmd_errors(&data, args, json),
        Cmd::Info => cmd_info(&data, json),
    }
}

fn runtime() -> Result<tokio::runtime::Runtime> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()
        .context("starting the async runtime")
}

fn default_download_dir() -> PathBuf {
    std::env::var_os("MDM_DOWNLOADS")
        .filter(|v| !v.is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

fn parse_status(s: &str) -> Result<Status> {
    match s.trim().to_ascii_lowercase().as_str() {
        "downloading" | "running" => Ok(Status::Downloading),
        "paused" | "stopped" | "interrupted" => Ok(Status::Paused),
        "done" | "complete" | "completed" => Ok(Status::Done),
        "failed" | "error" => Ok(Status::Failed),
        other => anyhow::bail!("unknown status `{other}`: downloading, paused, done or failed"),
    }
}

fn status_word(status: Status) -> &'static str {
    match status {
        Status::Downloading => "downloading",
        Status::Paused => "paused",
        Status::Done => "done",
        Status::Failed => "failed",
    }
}

fn cmd_get(data: &Path, args: GetArgs, json: bool) -> Result<ExitCode> {
    let GetArgs {
        urls,
        output,
        connections,
        headers,
        referer,
        user_agent,
        cookie,
        checksum,
        mirrors,
        limit,
        proxy,
        dns,
        adapter,
    } = args;
    for url in &urls {
        if !mdm_engine::supported(url) {
            anyhow::bail!("unsupported address `{url}`: http, https and ftp are downloaded");
        }
    }
    let output_is_default = output.is_none();
    let output = output.unwrap_or_else(default_download_dir);
    let raw_output = output.to_string_lossy().into_owned();
    let to_dir = output_is_default
        || urls.len() > 1
        || output.is_dir()
        || raw_output == "."
        || raw_output.ends_with('/')
        || raw_output.ends_with(std::path::MAIN_SEPARATOR);
    if to_dir {
        std::fs::create_dir_all(&output)
            .with_context(|| format!("creating the output folder {}", output.display()))?;
    } else if let Some(parent) = output.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating the output folder {}", parent.display()))?;
    }
    let output_abs = std::path::absolute(&output).unwrap_or(output);
    let cookie = read_cookie(cookie, std::io::stdin())?;
    // Fail early on a malformed header, before any download is recorded.
    build_headers(
        &headers,
        referer.clone(),
        user_agent.clone(),
        cookie.clone(),
    )?;
    let speed_limit = match limit.as_deref() {
        Some(text) => Some(parse_rate(text).map_err(anyhow::Error::msg)?),
        None => None,
    };
    let mirrors_text: Vec<String> = mirrors.iter().map(ToString::to_string).collect();
    // The proxy: the command's `--proxy`, else the saved setting, else the system's settings.
    let config = Config::load(data)?;
    let proxy_setting = proxy
        .or_else(|| config.proxy.clone())
        .unwrap_or_else(|| DEFAULT_PROXY.to_owned());
    download::parse_proxy(&proxy_setting).map_err(anyhow::Error::msg)?;
    let proxy = Some(proxy_setting);
    let rt = runtime()?;
    let mut code = ExitCode::SUCCESS;
    for url in urls {
        let created = now();
        let mut record = Record {
            id: 0,
            url: url.to_string(),
            output: output_abs.to_string_lossy().into_owned(),
            to_dir,
            connections,
            headers: headers.clone(),
            referer: referer.clone(),
            user_agent: user_agent.clone(),
            checksum: checksum.clone(),
            mirrors: mirrors_text.clone(),
            speed_limit,
            proxy: proxy.clone(),
            dns: dns.clone(),
            adapter: adapter.clone(),
            file: None,
            state_file: None,
            status: Status::Downloading,
            pid: Some(std::process::id()),
            downloaded: 0,
            size: None,
            error: None,
            created_at: created,
            updated_at: created,
        };
        let id = Store::update(data, |store| {
            let id = store.new_id();
            record.id = id;
            store.downloads.push(record.clone());
            Ok(id)
        })?;
        let (options, request_headers) = match build_options(&record, None, cookie.clone()) {
            Ok(pair) => pair,
            Err(error) => {
                let message = format!("{error:#}");
                Store::update(data, |store| {
                    if let Some(record) = store.get_mut(id) {
                        record.status = Status::Failed;
                        record.pid = None;
                        record.error = Some(message.clone());
                        record.updated_at = now();
                    }
                    Ok(())
                })?;
                return Err(error);
            }
        };
        let dest = if to_dir {
            Destination::Dir(output_abs.clone())
        } else {
            Destination::File(output_abs.clone())
        };
        let ctx = Ctx { dir: data, json };
        // The engine starts its task on the Tokio runtime, so it is created inside `block_on`.
        let ending = rt.block_on(async move {
            let dl = Download::start(
                Request {
                    url,
                    headers: request_headers,
                    dest,
                },
                options,
            );
            drive(&ctx, id, dl).await
        })?;
        match ending {
            Ending::Done => {}
            Ending::Paused => break,
            Ending::Failed => code = ExitCode::FAILURE,
        }
    }
    Ok(code)
}

fn cmd_list(data: &Path, args: ListArgs, json: bool) -> Result<ExitCode> {
    let store = Store::update(data, |store| {
        store.reconcile();
        Ok(store.clone())
    })?;
    let status_filter = match args.status.as_deref() {
        Some(text) => Some(parse_status(text)?),
        None => None,
    };
    let search = args.search.map(|text| text.to_lowercase());
    let records: Vec<&Record> = store
        .downloads
        .iter()
        .filter(|record| {
            status_filter.is_none_or(|status| record.status == status)
                && search.as_ref().is_none_or(|needle| {
                    record.url.to_lowercase().contains(needle)
                        || record.output.to_lowercase().contains(needle)
                        || record
                            .file
                            .as_ref()
                            .is_some_and(|file| file.to_lowercase().contains(needle))
                })
        })
        .collect();
    if json {
        println!("{}", serde_json::to_string(&records)?);
        return Ok(ExitCode::SUCCESS);
    }
    if records.is_empty() {
        println!("No downloads.");
        return Ok(ExitCode::SUCCESS);
    }
    println!(
        "{:>4}  {:<11}  {:>7}  {:>12}  FILE",
        "ID", "STATUS", "PROGRESS", "SIZE"
    );
    for record in records {
        let name = record.file.clone().unwrap_or_else(|| record.url.clone());
        let note = match (&record.status, &record.error) {
            (Status::Failed, Some(error)) | (Status::Paused, Some(error)) => {
                format!("  ({})", shorten(error, 60))
            }
            _ => String::new(),
        };
        println!(
            "{:>4}  {:<11}  {:>7}  {:>12}  {}{}",
            record.id,
            status_word(record.status),
            percent(
                record.downloaded,
                record.size,
                record.status == Status::Done
            ),
            record.size.map_or_else(|| "-".to_owned(), human_size),
            shorten(&name, 64),
            note
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_status(data: &Path, id: u64, json: bool) -> Result<ExitCode> {
    let store = Store::update(data, |store| {
        store.reconcile();
        Ok(store.clone())
    })?;
    let record = store
        .get(id)
        .ok_or_else(|| anyhow::anyhow!("no download with id {id}"))?;
    if json {
        println!("{}", serde_json::to_string(record)?);
        return Ok(ExitCode::SUCCESS);
    }
    println!("ID:           {}", record.id);
    println!("Status:       {}", status_word(record.status));
    println!("URL:          {}", record.url);
    if let Some(file) = record
        .file
        .clone()
        .or_else(|| (!record.to_dir).then(|| record.output.clone()))
    {
        println!("File:         {file}");
    }
    match record.size {
        Some(size) => println!("Size:         {} ({size} bytes)", human_size(size)),
        None => println!("Size:         unknown"),
    }
    println!(
        "Downloaded:   {} ({})",
        human_size(record.downloaded),
        percent(
            record.downloaded,
            record.size,
            record.status == Status::Done
        )
    );
    println!("Connections:  {}", record.connections);
    if let Some(limit) = record.speed_limit {
        println!("Speed limit:  {}/s", human_size(limit));
    }
    if let Some(pid) = record.pid {
        println!("Process:      {pid}");
    }
    if let Some(state) = &record.state_file {
        println!("Resume state: {state}");
    }
    if let Some(error) = &record.error {
        println!("Error:        {error}");
    }
    if record.created_at > 0 {
        println!("Created:      {}", fmt_time(record.created_at));
    }
    if record.updated_at > 0 {
        println!("Updated:      {}", fmt_time(record.updated_at));
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_pause(data: &Path, ids: Vec<u64>, json: bool) -> Result<ExitCode> {
    let store = Store::update(data, |store| {
        store.reconcile();
        Ok(store.clone())
    })?;
    for &id in &ids {
        if store.get(id).is_none() {
            anyhow::bail!("no download with id {id}");
        }
    }
    let mut paused_ids = Vec::new();
    for &id in &ids {
        let Some(record) = store.get(id) else {
            continue;
        };
        match record.status {
            Status::Downloading => {
                let marker = store::pause_marker(data, id);
                std::fs::write(&marker, b"")
                    .with_context(|| format!("writing {}", marker.display()))?;
                diag::record_ignored(
                    data,
                    &diag::Event::operation("pause.requested", format!("download #{id}"))
                        .with_data(json!({ "id": id, "pid": record.pid })),
                );
                let deadline = Instant::now() + Duration::from_secs(10);
                let mut paused = false;
                while Instant::now() < deadline {
                    std::thread::sleep(Duration::from_millis(50));
                    let fresh = Store::read(data)?;
                    if fresh
                        .get(id)
                        .is_none_or(|current| current.status != Status::Downloading)
                    {
                        paused = true;
                        break;
                    }
                }
                if paused {
                    paused_ids.push(id);
                    if !json {
                        println!("Paused download #{id}.");
                    }
                } else {
                    let _ = std::fs::remove_file(&marker);
                    diag::record_ignored(
                        data,
                        &diag::Event::warning(
                            "pause.timeout",
                            format!("download #{id} did not pause in time"),
                        )
                        .with_data(json!({ "id": id, "pid": record.pid })),
                    );
                    anyhow::bail!(
                        "download #{id} did not pause in time (pid {:?})",
                        record.pid
                    );
                }
            }
            Status::Paused => {
                paused_ids.push(id);
                if !json {
                    println!("Download #{id} is already paused.");
                }
            }
            Status::Done => {
                if !json {
                    println!("Download #{id} is already complete.");
                }
            }
            Status::Failed => {
                if !json {
                    println!("Download #{id} has failed; use `mdm resume {id}` to try again.");
                }
            }
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string(&json!({ "paused": paused_ids }))?
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_resume(data: &Path, args: ResumeArgs, json: bool) -> Result<ExitCode> {
    let store = Store::update(data, |store| {
        store.reconcile();
        Ok(store.clone())
    })?;
    let ids: Vec<u64> = if args.target.eq_ignore_ascii_case("all") {
        store
            .downloads
            .iter()
            .filter(|record| matches!(record.status, Status::Paused | Status::Failed))
            .map(|record| record.id)
            .collect()
    } else {
        let id: u64 = args
            .target
            .parse()
            .map_err(|_| anyhow::anyhow!("`{}` is not a download id or \"all\"", args.target))?;
        vec![id]
    };
    if ids.is_empty() {
        if json {
            println_json(&json!({ "event": "nothing-to-resume" }));
        } else {
            println!("Nothing to resume.");
        }
        return Ok(ExitCode::SUCCESS);
    }
    let cookie = read_cookie(args.cookie, std::io::stdin())?;
    let rt = runtime()?;
    let ctx = Ctx { dir: data, json };
    let mut code = ExitCode::SUCCESS;
    for id in ids {
        match rt.block_on(resume_one(&ctx, id, args.connections, cookie.clone()))? {
            Ending::Done => {}
            Ending::Paused => break,
            Ending::Failed => code = ExitCode::FAILURE,
        }
    }
    Ok(code)
}

fn delete_files(data: &Path, record: &Record) {
    let mut paths: Vec<PathBuf> = Vec::new();
    let dest = record
        .file
        .as_deref()
        .map(PathBuf::from)
        .or_else(|| (!record.to_dir).then(|| PathBuf::from(&record.output)));
    if let Some(dest) = dest {
        paths.push(mdm_engine::naming::part_path(&dest));
        paths.push(dest);
    }
    if let Some(state) = &record.state_file {
        paths.push(PathBuf::from(state));
    }
    for path in paths {
        if path.is_file()
            && let Err(e) = std::fs::remove_file(&path)
        {
            diag::record_ignored(
                data,
                &diag::Event::warning(
                    "file.delete-failed",
                    format!("removing {}: {e}", path.display()),
                ),
            );
        }
    }
}

fn cmd_remove(data: &Path, args: RemoveArgs, json: bool) -> Result<ExitCode> {
    let store = Store::update(data, |store| {
        store.reconcile();
        Ok(store.clone())
    })?;
    for &id in &args.ids {
        let record = store
            .get(id)
            .ok_or_else(|| anyhow::anyhow!("no download with id {id}"))?;
        if record.status == Status::Downloading && record.pid.is_some_and(store::pid_alive) {
            anyhow::bail!("download #{id} is still running; pause it first (`mdm pause {id}`)");
        }
    }
    let mut removed = Vec::new();
    for &id in &args.ids {
        if args.delete
            && let Some(record) = store.get(id)
        {
            delete_files(data, record);
        }
        Store::update(data, |fresh| {
            fresh.downloads.retain(|record| record.id != id);
            Ok(())
        })?;
        removed.push(id);
        if !json {
            println!("Removed download #{id}.");
        }
    }
    if json {
        println!("{}", serde_json::to_string(&json!({ "removed": removed }))?);
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_clean(data: &Path, args: CleanArgs, json: bool) -> Result<ExitCode> {
    let store = Store::update(data, |store| {
        store.reconcile();
        Ok(store.clone())
    })?;
    let ids: Vec<u64> = store
        .downloads
        .iter()
        .filter(|record| {
            if args.all {
                record.status != Status::Downloading
            } else {
                record.status == Status::Done
            }
        })
        .map(|record| record.id)
        .collect();
    if !ids.is_empty() {
        Store::update(data, |fresh| {
            fresh.downloads.retain(|record| !ids.contains(&record.id));
            Ok(())
        })?;
    }
    if json {
        println!("{}", serde_json::to_string(&json!({ "removed": ids }))?);
    } else if ids.is_empty() {
        println!("Nothing to clean.");
    } else {
        println!("Removed {} record(s).", ids.len());
    }
    Ok(ExitCode::SUCCESS)
}

fn proxy_description(setting: &str) -> &'static str {
    match setting.trim().to_ascii_lowercase().as_str() {
        "system" => "follow the system's proxy settings",
        "none" | "direct" => "direct connection, no proxy",
        _ => "manual proxy",
    }
}

fn cmd_config(data: &Path, args: ConfigArgs, json: bool) -> Result<ExitCode> {
    let mut config = Config::load(data)?;
    let mut changed = false;
    if args.default {
        config.proxy = None;
        changed = true;
    } else if let Some(proxy) = args.proxy {
        config.proxy = Some(proxy);
        changed = true;
    }
    if changed {
        config.save(data)?;
        diag::record_ignored(
            data,
            &diag::Event::operation("config.saved", "settings saved")
                .with_data(json!({ "proxy": config.proxy })),
        );
    }
    let effective = config
        .proxy
        .clone()
        .unwrap_or_else(|| DEFAULT_PROXY.to_owned());
    let source = if config.proxy.is_some() {
        "config"
    } else {
        "default"
    };
    if json {
        println!(
            "{}",
            serde_json::to_string(&json!({
                "proxy": effective,
                "proxy_source": source,
                "description": proxy_description(&effective),
                "config": Config::path(data).to_string_lossy(),
            }))?
        );
    } else {
        if changed {
            println!("Saved.");
        }
        println!(
            "Proxy:          {} ({}){}",
            effective,
            proxy_description(&effective),
            if source == "default" { ", default" } else { "" }
        );
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_errors(data: &Path, args: ErrorsArgs, json: bool) -> Result<ExitCode> {
    if args.clear {
        errors::clear(data)?;
        diag::clear(data).context("clearing the diagnostic events")?;
        if json {
            println!(
                "{}",
                serde_json::to_string(&json!({
                    "cleared": true,
                    "errors_dir": errors::dir(data).to_string_lossy(),
                    "diag_log": diag::path(data).to_string_lossy(),
                }))?
            );
        } else {
            println!(
                "Cleared the recorded errors and diagnostic events ({}).",
                errors::dir(data).display()
            );
        }
        return Ok(ExitCode::SUCCESS);
    }
    let mut entries = errors::read(data);
    if args.limit > 0 && entries.len() > args.limit {
        entries = entries.split_off(entries.len() - args.limit);
    }
    if json {
        println!("{}", serde_json::to_string(&entries)?);
        return Ok(ExitCode::SUCCESS);
    }
    if entries.is_empty() {
        println!("No errors recorded.");
        return Ok(ExitCode::SUCCESS);
    }
    for entry in entries {
        let tag = match entry.id {
            Some(id) => format!("{} #{id}", entry.kind),
            None => entry.kind.clone(),
        };
        let count = if entry.count > 1 {
            format!(" x{}", entry.count)
        } else {
            String::new()
        };
        println!(
            "{}  {:<12}{}  {}",
            fmt_time(entry.time),
            tag,
            count,
            entry.message.replace('\n', " ")
        );
        if let Some(command) = &entry.command {
            println!("    command:   {command}");
        }
        if let Some(url) = &entry.url {
            println!("    url:       {url}");
        }
        if let Some(path) = &entry.path {
            println!("    file:      {path}");
        }
        if let Some(location) = &entry.location {
            println!("    location:  {location}");
        }
        if let Some(backtrace) = &entry.backtrace {
            println!("    backtrace:");
            for line in backtrace.lines().take(20) {
                println!("      {line}");
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_info(data: &Path, json: bool) -> Result<ExitCode> {
    let store = Store::read(data)?;
    let downloads = default_download_dir();
    let config = Config::load(data)?;
    let proxy = config
        .proxy
        .clone()
        .unwrap_or_else(|| DEFAULT_PROXY.to_owned());
    if json {
        println!(
            "{}",
            serde_json::to_string(&json!({
                "version": env!("CARGO_PKG_VERSION"),
                "data_dir": data.to_string_lossy(),
                "store": Store::path(data).to_string_lossy(),
                "default_output": downloads.to_string_lossy(),
                "proxy": proxy,
                "errors_dir": errors::dir(data).to_string_lossy(),
                "diag_log": diag::path(data).to_string_lossy(),
                "downloads": store.downloads.len(),
            }))?
        );
    } else {
        println!("Version:         {}", env!("CARGO_PKG_VERSION"));
        println!("Data folder:     {}", data.display());
        println!("Download list:   {}", Store::path(data).display());
        println!("Default output:  {}", downloads.display());
        println!("Proxy:           {} ({})", proxy, proxy_description(&proxy));
        println!("Error reports:   {}", errors::dir(data).display());
        println!("Diagnostics:     {}", diag::path(data).display());
        println!("Recorded:        {}", store.downloads.len());
    }
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<std::ffi::OsString> {
        list.iter().map(std::ffi::OsString::from).collect()
    }

    #[test]
    fn bare_urls_get_the_get_subcommand() {
        let normalized = normalize_args(args(&[
            "mdm",
            "--json",
            "https://example.com/a.bin",
            "-o",
            "out",
        ]));
        let texts: Vec<String> = normalized
            .iter()
            .map(|s| s.to_string_lossy().into_owned())
            .collect();
        assert_eq!(
            texts,
            vec![
                "mdm",
                "--json",
                "get",
                "https://example.com/a.bin",
                "-o",
                "out"
            ]
        );
        assert_eq!(
            normalize_args(args(&["mdm", "get", "https://example.com"])),
            args(&["mdm", "get", "https://example.com"])
        );
        assert_eq!(
            normalize_args(args(&["mdm", "status", "1"])),
            args(&["mdm", "status", "1"])
        );
        assert_eq!(
            normalize_args(args(&["mdm", "not-a-command"])),
            args(&["mdm", "not-a-command"])
        );
    }
}
