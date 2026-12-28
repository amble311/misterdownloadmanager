//! The terminal downloader's own data folder: a persistent list of downloads kept in
//! `downloads.json`, written atomically and guarded by a lock file.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::util::now;

/// The file inside the data folder holding the download list.
pub const STORE_FILE: &str = "downloads.json";
/// The file inside the data folder holding the tool's settings.
pub const CONFIG_FILE: &str = "config.json";

/// The folder the terminal tool keeps its state in: `MDM_DATA_DIR`, else the system's data
/// folder (`~/.local/share/mdm` on Linux).
pub fn data_dir() -> Result<PathBuf> {
    if let Some(dir) = std::env::var_os("MDM_DATA_DIR")
        && !dir.is_empty()
    {
        return Ok(PathBuf::from(dir));
    }
    let base = dirs::data_dir()
        .ok_or_else(|| anyhow::anyhow!("cannot find a data folder: set MDM_DATA_DIR"))?;
    Ok(base.join("mdm"))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Downloading,
    Paused,
    Done,
    Failed,
}

/// One download the tool knows about.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Record {
    pub id: u64,
    pub url: String,
    /// Absolute output path as requested: a folder, or the file itself when `to_dir` is false.
    pub output: String,
    /// Whether `output` is a folder (the server names the file inside it).
    #[serde(default)]
    pub to_dir: bool,
    #[serde(default = "default_connections")]
    pub connections: u32,
    /// Extra request headers as given (`"Name: value"`), without the Cookie one.
    #[serde(default)]
    pub headers: Vec<String>,
    #[serde(default)]
    pub referer: Option<String>,
    #[serde(default)]
    pub user_agent: Option<String>,
    /// The checksum argument as given, if any.
    #[serde(default)]
    pub checksum: Option<String>,
    #[serde(default)]
    pub mirrors: Vec<String>,
    /// Speed limit in bytes per second.
    #[serde(default)]
    pub speed_limit: Option<u64>,
    /// The `--proxy` argument as given.
    #[serde(default)]
    pub proxy: Option<String>,
    /// The `--dns` argument as given.
    #[serde(default)]
    pub dns: Option<String>,
    #[serde(default)]
    pub adapter: Option<String>,
    /// The final file path, once the engine has named it.
    #[serde(default)]
    pub file: Option<String>,
    /// The engine's resume state file, while one exists.
    #[serde(default)]
    pub state_file: Option<String>,
    pub status: Status,
    /// The process downloading it, while it runs.
    #[serde(default)]
    pub pid: Option<u32>,
    #[serde(default)]
    pub downloaded: u64,
    #[serde(default)]
    pub size: Option<u64>,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub created_at: u64,
    #[serde(default)]
    pub updated_at: u64,
}

fn default_connections() -> u32 {
    8
}

/// Settings saved in the data folder's `config.json`.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Config {
    /// Proxy to use: "system" (follow the system's proxy settings), "none" (direct), or an
    /// address (`http://`, `https://`, `socks5://`, ...). Unset means the default: the system's
    /// settings.
    #[serde(default)]
    pub proxy: Option<String>,
}

impl Config {
    pub fn path(dir: &Path) -> PathBuf {
        dir.join(CONFIG_FILE)
    }

    pub fn load(dir: &Path) -> Result<Config> {
        let path = Self::path(dir);
        match std::fs::read(&path) {
            Ok(bytes) if bytes.iter().all(u8::is_ascii_whitespace) => Ok(Config::default()),
            Ok(bytes) => serde_json::from_slice(&bytes)
                .with_context(|| format!("reading the settings {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Config::default()),
            Err(e) => Err(e).with_context(|| format!("reading the settings {}", path.display())),
        }
    }

    pub fn save(&self, dir: &Path) -> Result<()> {
        let _lock = Lock::acquire(dir)?;
        let bytes = serde_json::to_vec_pretty(self)?;
        write_atomic(dir, &Self::path(dir), &bytes)
    }
}

/// Write `bytes` to `path` by writing a temporary file beside it and renaming it over `path`.
fn write_atomic(dir: &Path, path: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::create_dir_all(dir)
        .with_context(|| format!("creating the data folder {}", dir.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".into());
    let tmp = dir.join(format!("{name}.tmp.{}", std::process::id()));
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

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Store {
    pub version: u32,
    pub next_id: u64,
    pub downloads: Vec<Record>,
}

impl Default for Store {
    fn default() -> Self {
        Store {
            version: 1,
            next_id: 1,
            downloads: Vec::new(),
        }
    }
}

impl Store {
    pub fn path(dir: &Path) -> PathBuf {
        dir.join(STORE_FILE)
    }

    pub fn load(dir: &Path) -> Result<Store> {
        let path = Self::path(dir);
        match std::fs::read(&path) {
            Ok(bytes) if bytes.iter().all(u8::is_ascii_whitespace) => Ok(Store::default()),
            Ok(bytes) => serde_json::from_slice(&bytes)
                .with_context(|| format!("reading the download list {}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Store::default()),
            Err(e) => {
                Err(e).with_context(|| format!("reading the download list {}", path.display()))
            }
        }
    }

    fn save(&self, dir: &Path) -> Result<()> {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("creating the data folder {}", dir.display()))?;
        let json = serde_json::to_vec_pretty(self)?;
        let path = Self::path(dir);
        let tmp = dir.join(format!("{STORE_FILE}.tmp.{}", std::process::id()));
        std::fs::write(&tmp, json).with_context(|| format!("writing {}", tmp.display()))?;
        if let Err(e) = std::fs::rename(&tmp, &path) {
            // Windows refuses to replace an existing file with a rename.
            let _ = std::fs::remove_file(&path);
            if let Err(e2) = std::fs::rename(&tmp, &path) {
                let _ = std::fs::remove_file(&tmp);
                return Err(e2).with_context(|| format!("writing {}", path.display()));
            }
            let _ = e;
        }
        Ok(())
    }

    /// Read the list under the lock.
    pub fn read(dir: &Path) -> Result<Store> {
        let _lock = Lock::acquire(dir)?;
        Store::load(dir)
    }

    /// Read, change and write the list under the lock. The change is saved even when it returns
    /// an error (so partial updates aren't lost), and its own result is returned.
    pub fn update<T>(dir: &Path, change: impl FnOnce(&mut Store) -> Result<T>) -> Result<T> {
        let _lock = Lock::acquire(dir)?;
        let mut store = Store::load(dir)?;
        let out = change(&mut store);
        store.save(dir)?;
        out
    }

    pub fn get(&self, id: u64) -> Option<&Record> {
        self.downloads.iter().find(|r| r.id == id)
    }

    pub fn get_mut(&mut self, id: u64) -> Option<&mut Record> {
        self.downloads.iter_mut().find(|r| r.id == id)
    }

    pub fn new_id(&mut self) -> u64 {
        let id = self.next_id.max(1);
        self.next_id = id + 1;
        id
    }

    /// A record left "downloading" by a process that is gone is really interrupted: show it as
    /// paused, ready to resume.
    pub fn reconcile(&mut self) {
        for record in &mut self.downloads {
            if record.status == Status::Downloading && !record.pid.is_some_and(pid_alive) {
                record.status = Status::Paused;
                record.pid = None;
                record.error = Some("interrupted".into());
                record.updated_at = now();
            }
        }
    }
}

/// The file a `pause <id>` command leaves for the running download to notice.
pub fn pause_marker(dir: &Path, id: u64) -> PathBuf {
    dir.join(format!("pause-{id}"))
}

/// Whether a process with this id is running.
pub fn pid_alive(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(all(unix, not(target_os = "linux")))]
    {
        std::process::Command::new("kill")
            .args(["-0", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false)
    }
    #[cfg(windows)]
    {
        std::process::Command::new("tasklist")
            .args(["/FI", &format!("PID eq {pid}"), "/NH"])
            .output()
            .map(|o| String::from_utf8_lossy(&o.stdout).contains(&pid.to_string()))
            .unwrap_or(false)
    }
    #[cfg(not(any(unix, windows)))]
    {
        let _ = pid;
        true
    }
}

/// A lock file beside the store, so two commands never clobber each other's changes.
struct Lock(PathBuf);

impl Lock {
    fn acquire(dir: &Path) -> Result<Lock> {
        std::fs::create_dir_all(dir)
            .with_context(|| format!("creating the data folder {}", dir.display()))?;
        let path = dir.join(format!("{STORE_FILE}.lock"));
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            match std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)
            {
                Ok(_) => return Ok(Lock(path)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
                    let stale = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .map(|t| t.elapsed().unwrap_or_default() > Duration::from_secs(30))
                        .unwrap_or(false);
                    if stale {
                        let _ = std::fs::remove_file(&path);
                        continue;
                    }
                    if Instant::now() >= deadline {
                        anyhow::bail!(
                            "the download list is locked by another process ({})",
                            path.display()
                        );
                    }
                    std::thread::sleep(Duration::from_millis(25));
                }
                Err(e) => {
                    return Err(e).with_context(|| format!("locking {}", path.display()));
                }
            }
        }
    }
}

impl Drop for Lock {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(id: u64) -> Record {
        Record {
            id,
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
            proxy: None,
            dns: None,
            adapter: None,
            file: None,
            state_file: None,
            status: Status::Paused,
            pid: None,
            downloaded: 0,
            size: None,
            error: None,
            created_at: 1,
            updated_at: 1,
        }
    }

    #[test]
    fn roundtrip_and_ids() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        let id = Store::update(dir, |s| {
            let id = s.new_id();
            s.downloads.push(sample(id));
            Ok(id)
        })
        .unwrap();
        assert_eq!(id, 1);
        let id2 = Store::update(dir, |s| {
            let id = s.new_id();
            s.downloads.push(sample(id));
            Ok(id)
        })
        .unwrap();
        assert_eq!(id2, 2);
        let loaded = Store::read(dir).unwrap();
        assert_eq!(loaded.downloads.len(), 2);
        assert_eq!(loaded.get(2).unwrap().url, "https://example.com/file.bin");
        assert!(!Store::path(dir).with_extension("json.lock").exists());
    }

    #[test]
    fn stale_downloading_becomes_paused() {
        let mut store = Store::default();
        let mut rec = sample(1);
        rec.status = Status::Downloading;
        rec.pid = Some(u32::MAX - 7);
        store.downloads.push(rec);
        store.reconcile();
        let rec = store.get(1).unwrap();
        assert_eq!(rec.status, Status::Paused);
        assert_eq!(rec.pid, None);
        assert_eq!(rec.error.as_deref(), Some("interrupted"));
    }

    #[test]
    fn live_process_is_left_alone() {
        let mut store = Store::default();
        let mut rec = sample(1);
        rec.status = Status::Downloading;
        rec.pid = Some(std::process::id());
        store.downloads.push(rec);
        store.reconcile();
        assert_eq!(store.get(1).unwrap().status, Status::Downloading);
    }

    #[test]
    fn config_default_follows_the_system_and_saves() {
        let dir = tempfile::tempdir().unwrap();
        let dir = dir.path();
        assert_eq!(Config::load(dir).unwrap().proxy, None);
        let settings = Config {
            proxy: Some("http://127.0.0.1:3128".into()),
        };
        settings.save(dir).unwrap();
        assert_eq!(
            Config::load(dir).unwrap().proxy.as_deref(),
            Some("http://127.0.0.1:3128")
        );
        Config { proxy: None }.save(dir).unwrap();
        assert_eq!(Config::load(dir).unwrap().proxy, None);
    }
}
