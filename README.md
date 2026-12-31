# Mister Download Manager — Terminal Edition

`mdm` is a terminal-only, command-driven download tool built on the Mister Download Manager
engine: multi-connection segmented downloads, resumable after Ctrl+C or a crash, a persistent
download list, and progress right in your terminal. No window, browser extension, background
service or daemon is needed.

[![GPL-3.0 license](https://img.shields.io/github/license/anefzaoui/misterdownloadmanager)](LICENSE)

## Build

```sh
cargo build --release
```

The binary is `target/release/mdm`. A plain `cargo build` at the workspace root builds only this
terminal tool (`workspace.default-members = ["crates/mdm"]`). The workspace contains just this
tool, the download engine it uses (`crates/engine`) and the local test server
(`crates/labserver`).

Requirements: Rust (stable, see `rust-toolchain.toml`), CMake and a C compiler (for the TLS
dependencies). No GUI libraries are linked.

## Install with npm

```sh
npm install -g .                 # from this checkout (or: npm install -g mdm-terminal once published)
mdm --version
```

The package ships a prebuilt Linux x64 binary (`bin/native/linux-x64/mdm`), so installing there
needs neither Rust nor a compiler. On other platforms (or if that binary doesn't match) the
first `mdm` run builds the native binary with Cargo, or run `npm run build` to do it up front;
Rust, CMake and a C compiler are needed then. `MDM_BINARY=/path/to/mdm` runs another prebuilt
executable instead.

## Usage

```text
mdm get <URL>...      Download one or more URLs (Ctrl+C pauses; continue later with resume)
mdm list              List recorded downloads (aliases: ls)
mdm status <ID>       Show one download's details (alias: show)
mdm pause <ID>...     Pause a running download; its data and resume state are kept (alias: stop)
mdm resume <ID|all>   Continue paused or failed downloads
mdm remove <ID>...    Remove downloads from the list (alias: rm)
mdm clean             Remove finished downloads from the list
mdm config            Show or change settings (the proxy, saved in config.json)
mdm errors            Show collected errors (alias: log)
mdm info              Show the data folder, the list file, the proxy and the version
```

A bare address works without `get`: `mdm https://example.com/file.bin` is the same as
`mdm get https://example.com/file.bin` (global options such as `--json` may come first).

### Examples

```sh
# Download into the current folder (the server names the file)
mdm get https://example.com/archive.tar.gz

# Into a folder, or as an exact file name
mdm get https://example.com/file.iso -o ~/Downloads
mdm get https://example.com/file.iso -o ~/Downloads/linux.iso

# More connections, a speed limit, a required SHA-256
mdm get https://example.com/big.bin -n 16 --limit 2M --checksum sha256:<hex>

# Several URLs, a Referer / cookie, custom headers, mirrors, a proxy
mdm get https://example.com/a https://example.com/b -o ./incoming \
  -r https://example.com/page --cookie "session=..." -H "Accept-Language: en" \
  --mirror https://mirror.example.com/a --proxy socks5://127.0.0.1:1080

# Machine-readable output (one JSON object per line for downloads)
mdm --json get https://example.com/file.bin
mdm --json list
mdm --json status 1
```

### Pause and resume

- `Ctrl+C` while `mdm get` runs pauses the download and prints how to continue.
- From another terminal, `mdm pause <ID>` asks the running process to pause; `mdm list` shows
  its progress at any time.
- `mdm resume <ID>` continues from the engine's resume state in the same folder; if the process
  crashed before any state was written, it starts again from the recorded URL and options.
- `mdm resume all` continues every paused or failed download.
- A paused download that hasn't been resumed for 7 days is cleaned up automatically: on the
  next `mdm` command its partial file, resume state and list entry are removed (a
  `cleanup.expired` diagnostic event records what went; failures leave a `cleanup.failed` warning).

### Proxy

By default `mdm` follows the system's proxy settings: `HTTP_PROXY`, `HTTPS_PROXY`, `ALL_PROXY`
and `NO_PROXY` on Linux and macOS, and Windows' own Internet Settings on Windows. Set a proxy
by hand (saved in `config.json` for later commands), or override it for one download:

```sh
mdm config --proxy http://127.0.0.1:3128          # a manual proxy
mdm config --proxy socks5://ann@127.0.0.1:1080    # login: password in MDM_PROXY_PASSWORD
mdm config --proxy none                           # direct, never a proxy
mdm config --default                              # back to following the system
mdm config                                        # show the current setting
mdm get URL --proxy http://127.0.0.1:3128         # this download only
```

Each download remembers the proxy it used, so `resume` keeps working with the same proxy even
after `mdm config` changes. Passwords are never accepted on the command line: put the user name
in the address and the password in `$MDM_PROXY_PASSWORD`.

### Error collection and diagnostics

Two kinds of records live in the data folder:

- **Diagnostic events** (`diag.jsonl`): one JSON object per line for key operations
  (`command.start`, `download.start`, `download.done`, `config.saved`), failures
  (`command.failed`, `download.failed`, `cli.rejected`), fallbacks (checksum mismatch, restarting
  without resume state), aborts (Ctrl+C, pause) and crashes (`panic`). The stream rotates to
  `diag.jsonl.1` at 2 MiB, and the most recent events stay in memory for error reports.
- **Error reports** (`errors/`): one JSON file per signature for failed downloads (with their id,
  URL, file, error and download state), command errors (`Error: …` failures and rejected
  command-line arguments) and panics (with source location and, when `RUST_BACKTRACE=1` is set, a
  backtrace). Repeated identical errors increment `count` instead of adding a new report; each
  report carries the version / OS / architecture / working directory, the command line or
  download context, and the diagnostic events recorded before it. At most 100 reports are kept
  (oldest dropped). URLs' passwords and values of `Authorization`, `Cookie`, `password`, `token`
  and `secret` are redacted before writing.

Entries from the legacy `errors.log` / `errors.log.1` files are moved into `errors/` automatically
on the next command. Collected errors never change a command's output or exit code.

```sh
mdm errors              # the 20 most recent error reports, human-readable
mdm errors --limit 0    # every recorded report
mdm errors --json       # as a JSON array with context and breadcrumbs
mdm errors --clear      # delete the recorded reports and diagnostic events
```

### Data folder

The download list (`downloads.json`), settings (`config.json`), lock file and pause markers live
in:

1. `$MDM_DATA_DIR` if set,
2. otherwise the system's data folder: `~/.local/share/mdm` on Linux, `%APPDATA%\mdm` on Windows,
   `~/Library/Application Support/mdm` on macOS.

The default output folder is the current directory, or `$MDM_DOWNLOADS` when set.

## Tests

```sh
cargo test -p mdm-terminal
```

The end-to-end tests run the real `mdm` binary against the workspace's local lab HTTP server,
including pausing a download from a second process and resuming it.
