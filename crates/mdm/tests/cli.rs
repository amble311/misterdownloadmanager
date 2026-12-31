//! End-to-end tests: the real `mdm` binary against the lab HTTP server.

use std::fs::File;
use std::path::Path;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

use mdm_labserver::{Config, Faults, LabServer, content};

fn run(data: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_mdm"))
        .args(args)
        .env("MDM_DATA_DIR", data)
        .env_remove("MDM_DOWNLOADS")
        .env_remove("MDM_PROXY_PASSWORD")
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove("no_proxy")
        .output()
        .expect("running mdm")
}

fn first_record(data: &Path) -> Option<serde_json::Value> {
    let text = std::fs::read_to_string(data.join("downloads.json")).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    value["downloads"].as_array()?.first().cloned()
}

async fn server(faults: &str) -> LabServer {
    LabServer::start(Config {
        faults: Faults::parse(faults).unwrap_or_default(),
        ..Config::default()
    })
    .await
    .unwrap()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn get_list_status_remove() {
    let server = server("").await;
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let url = server.url("/gen/256K/a.bin?seed=7");

    let output = run(
        data.path(),
        &["get", &url, "-o", out.path().to_str().unwrap(), "--json"],
    );
    assert!(
        output.status.success(),
        "status: {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let events = String::from_utf8_lossy(&output.stdout);
    assert!(
        events
            .lines()
            .any(|line| line.contains("\"event\":\"done\"")),
        "no done event: {events}"
    );

    let record = first_record(data.path()).expect("record saved");
    assert_eq!(record["status"], "done");
    let file = Path::new(record["file"].as_str().unwrap()).to_path_buf();
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(bytes.len(), 256 * 1024);
    let mut want = vec![0u8; bytes.len()];
    content::fill(7, 0, &mut want);
    assert!(bytes == want, "downloaded bytes differ from the server's");

    let listed = run(data.path(), &["list", "--json"]);
    assert!(listed.status.success());
    let listed = String::from_utf8_lossy(&listed.stdout);
    assert!(listed.contains("\"status\":\"done\""), "{listed}");
    assert!(listed.contains("a.bin"), "{listed}");

    let status = run(data.path(), &["status", "1"]);
    assert!(status.status.success());
    let status = String::from_utf8_lossy(&status.stdout);
    assert!(status.contains("Status:       done"), "{status}");

    let removed = run(data.path(), &["remove", "1", "--delete"]);
    assert!(
        removed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&removed.stderr)
    );
    assert!(!file.exists(), "the finished file should be deleted");
    let listed = run(data.path(), &["list", "--json"]);
    assert_eq!(String::from_utf8_lossy(&listed.stdout).trim(), "[]");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pause_and_resume_from_another_process() {
    let server = server("rate=1M").await;
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let log = data.path().join("child.log");
    let url = server.url("/gen/4M/big.bin?seed=3");

    let mut child = Command::new(env!("CARGO_BIN_EXE_mdm"))
        .args([
            "get",
            &url,
            "-o",
            out.path().to_str().unwrap(),
            "-n",
            "1",
            "--proxy",
            "none",
        ])
        .env("MDM_DATA_DIR", data.path())
        .env_remove("HTTP_PROXY")
        .env_remove("HTTPS_PROXY")
        .env_remove("ALL_PROXY")
        .env_remove("NO_PROXY")
        .env_remove("http_proxy")
        .env_remove("https_proxy")
        .env_remove("all_proxy")
        .env_remove("no_proxy")
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(File::create(&log).unwrap()))
        .spawn()
        .expect("spawning mdm get");

    // Wait for some bytes to be on disk before pausing.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            let text = std::fs::read_to_string(&log).unwrap_or_default();
            panic!("download ended too early ({status}): {text}");
        }
        if let Some(record) = first_record(data.path())
            && record["status"] == "downloading"
            && record["downloaded"].as_u64().unwrap_or(0) >= 64 * 1024
        {
            break;
        }
        assert!(Instant::now() < deadline, "download did not start in time");
        std::thread::sleep(Duration::from_millis(50));
    }

    let paused = run(data.path(), &["pause", "1"]);
    assert!(
        paused.status.success(),
        "pause failed: {}",
        String::from_utf8_lossy(&paused.stderr)
    );
    let exited = loop {
        if let Some(status) = child.try_wait().unwrap() {
            break status;
        }
        assert!(
            Instant::now() < deadline,
            "download process did not stop after pause"
        );
        std::thread::sleep(Duration::from_millis(50));
    };
    assert!(
        exited.success(),
        "child failed: {}",
        std::fs::read_to_string(&log).unwrap_or_default()
    );
    let diag = std::fs::read_to_string(data.path().join("diag.jsonl")).unwrap_or_default();
    assert!(
        diag.lines()
            .any(|line| line.contains("\"event\":\"command.finish\"")
                && line.contains("\"outcome\":\"paused\"")),
        "{diag}"
    );
    let record = first_record(data.path()).expect("record saved");
    assert_eq!(record["status"], "paused");
    let state = record["state_file"].as_str().expect("resume state kept");
    assert!(
        Path::new(state).is_file(),
        "resume state file missing: {state}"
    );

    let resumed = run(data.path(), &["resume", "1"]);
    assert!(
        resumed.status.success(),
        "resume failed: {}",
        String::from_utf8_lossy(&resumed.stderr)
    );
    let record = first_record(data.path()).expect("record saved");
    assert_eq!(record["status"], "done");
    let file = Path::new(record["file"].as_str().unwrap()).to_path_buf();
    let bytes = std::fs::read(&file).unwrap();
    assert_eq!(bytes.len(), 4 * 1024 * 1024);
    let mut want = vec![0u8; bytes.len()];
    content::fill(3, 0, &mut want);
    assert!(bytes == want, "resumed file differs from the server's");
}

#[test]
fn config_sets_and_resets_the_proxy() {
    let data = tempfile::tempdir().unwrap();
    let show = run(data.path(), &["config", "--json"]);
    assert!(
        show.status.success(),
        "{}",
        String::from_utf8_lossy(&show.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&show.stdout).unwrap();
    assert_eq!(value["proxy"], "system");
    assert_eq!(value["proxy_source"], "default");

    let set = run(
        data.path(),
        &["config", "--proxy", "http://127.0.0.1:3128", "--json"],
    );
    assert!(
        set.status.success(),
        "{}",
        String::from_utf8_lossy(&set.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&set.stdout).unwrap();
    assert_eq!(value["proxy"], "http://127.0.0.1:3128");
    assert_eq!(value["proxy_source"], "config");

    let show = run(data.path(), &["config", "--json"]);
    let value: serde_json::Value = serde_json::from_slice(&show.stdout).unwrap();
    assert_eq!(value["proxy"], "http://127.0.0.1:3128");

    let info = run(data.path(), &["info", "--json"]);
    let value: serde_json::Value = serde_json::from_slice(&info.stdout).unwrap();
    assert_eq!(value["proxy"], "http://127.0.0.1:3128");

    let back = run(data.path(), &["config", "--default", "--json"]);
    assert!(
        back.status.success(),
        "{}",
        String::from_utf8_lossy(&back.stderr)
    );
    let value: serde_json::Value = serde_json::from_slice(&back.stdout).unwrap();
    assert_eq!(value["proxy"], "system");
    assert_eq!(value["proxy_source"], "default");

    let bad = run(data.path(), &["config", "--proxy", "ftp://127.0.0.1:21"]);
    assert!(!bad.status.success());
}

#[test]
fn errors_are_collected_and_can_be_read_and_cleared() {
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();

    // A failed download is collected with its id and URL.
    let failed = run(
        data.path(),
        &[
            "get",
            "http://127.0.0.1:1/nothing.bin",
            "-o",
            out.path().to_str().unwrap(),
            "--proxy",
            "none",
        ],
    );
    assert!(!failed.status.success());
    let listed = run(data.path(), &["errors", "--json"]);
    assert!(listed.status.success());
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["kind"], "download");
    assert_eq!(entries[0]["id"], 1);
    assert!(entries[0]["url"].as_str().unwrap().contains("127.0.0.1:1"));

    // A command error is collected with the command's name.
    let missing = run(data.path(), &["status", "9"]);
    assert!(!missing.status.success());
    let listed = run(data.path(), &["errors", "--json"]);
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 2, "{entries:?}");
    assert_eq!(entries[1]["kind"], "command");
    assert_eq!(entries[1]["command"], "status");
    assert!(
        entries[1]["message"]
            .as_str()
            .unwrap()
            .contains("no download with id 9")
    );

    // An argument error is collected too.
    let bad_args = run(data.path(), &["get", "--not-an-option"]);
    assert!(!bad_args.status.success());
    let listed = run(data.path(), &["errors", "--json"]);
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 3, "{entries:?}");
    assert_eq!(entries[2]["kind"], "cli");

    // The human view and --limit work; --clear removes everything.
    let human = run(data.path(), &["errors", "--limit", "2"]);
    assert!(human.status.success());
    let text = String::from_utf8_lossy(&human.stdout);
    assert!(text.contains("command") && text.contains("cli"), "{text}");
    assert!(!text.contains("download #1"), "{text}");

    let cleared = run(data.path(), &["errors", "--clear"]);
    assert!(cleared.status.success());
    let empty = run(data.path(), &["errors"]);
    assert_eq!(
        String::from_utf8_lossy(&empty.stdout).trim(),
        "No errors recorded."
    );
    let diag = std::fs::read_to_string(data.path().join("diag.jsonl")).unwrap_or_default();
    assert!(!diag.contains("download.failed"), "{diag}");
    assert!(!diag.contains("cli.rejected"), "{diag}");
    assert!(!diag.contains("command.failed"), "{diag}");
}

#[test]
fn errors_are_deduped_redacted_and_carry_breadcrumbs() {
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();

    let missing = run(data.path(), &["status", "9"]);
    assert!(!missing.status.success());
    let missing = run(data.path(), &["status", "10"]);
    assert!(!missing.status.success());

    let listed = run(data.path(), &["errors", "--json"]);
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["kind"], "command");
    assert_eq!(entries[0]["count"], 2);
    assert_eq!(
        entries[0]["environment"]["version"],
        env!("CARGO_PKG_VERSION")
    );
    assert!(entries[0]["first_seen"].as_u64().is_some());
    let breadcrumbs = entries[0]["breadcrumbs"].as_array().unwrap();
    assert!(
        breadcrumbs
            .iter()
            .any(|event| event["event"] == "command.start"),
        "{breadcrumbs:?}"
    );
    assert!(
        breadcrumbs
            .iter()
            .all(|event| event["event"] != "command.failed"),
        "{breadcrumbs:?}"
    );

    // A failed download leaves an error report with context and breadcrumbs, and its URL's
    // password is redacted in both the report and the diagnostic stream.
    let failed = run(
        data.path(),
        &[
            "get",
            "http://ann:secret@127.0.0.1:1/nothing.bin",
            "-o",
            out.path().to_str().unwrap(),
            "--proxy",
            "none",
        ],
    );
    assert!(!failed.status.success());
    let listed = run(data.path(), &["errors", "--json"]);
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    let download = entries
        .iter()
        .find(|entry| entry["kind"] == "download")
        .expect("download error report");
    assert_eq!(download["count"], 1);
    assert!(download["context"]["downloaded"].as_u64().is_some());
    assert!(
        download["breadcrumbs"]
            .as_array()
            .unwrap()
            .iter()
            .any(|event| event["event"] == "download.start"),
        "{}",
        download["breadcrumbs"]
    );

    let diag = std::fs::read_to_string(data.path().join("diag.jsonl")).unwrap();
    assert!(!diag.contains("secret"), "{diag}");
    assert!(
        diag.lines()
            .all(|line| serde_json::from_str::<serde_json::Value>(line).is_ok()),
        "{diag}"
    );
    assert!(diag.contains("\"download.start\"") || diag.contains("\"command.start\""));
    assert!(diag.contains("\"download.failed\""));
    for file in std::fs::read_dir(data.path().join("errors")).unwrap() {
        let text = std::fs::read_to_string(file.unwrap().path()).unwrap();
        assert!(!text.contains("secret"), "{text}");
    }

    let info = run(data.path(), &["info", "--json"]);
    let value: serde_json::Value = serde_json::from_slice(&info.stdout).unwrap();
    assert!(value["errors_dir"].as_str().unwrap().ends_with("errors"));
    assert!(value["diag_log"].as_str().unwrap().ends_with("diag.jsonl"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bare_url_without_get_is_downloaded() {
    let server = server("").await;
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let url = server.url("/gen/64K/direct.bin?seed=11");
    let output = run(
        data.path(),
        &["--json", &url, "-o", out.path().to_str().unwrap()],
    );
    assert!(
        output.status.success(),
        "status: {}\nstdout: {}\nstderr: {}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        String::from_utf8_lossy(&output.stdout).contains("\"event\":\"done\""),
        "{}",
        String::from_utf8_lossy(&output.stdout)
    );
    let record = first_record(data.path()).expect("record saved");
    assert_eq!(record["status"], "done");
    assert!(out.path().join("direct.bin").is_file());
}

#[test]
fn legacy_error_log_is_migrated() {
    let data = tempfile::tempdir().unwrap();
    let legacy = data.path().join("errors.log");
    std::fs::write(
        &legacy,
        "{\"time\":100,\"kind\":\"download\",\"message\":\"timed out\",\"id\":2}\n",
    )
    .unwrap();
    let listed = run(data.path(), &["errors", "--json"]);
    assert!(listed.status.success());
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["kind"], "download");
    assert_eq!(entries[0]["id"], 2);
    assert!(!legacy.exists(), "the legacy log should be removed");
}

#[test]
fn expired_paused_downloads_are_cleaned_up() {
    let data = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();

    // An old paused download (8 days) and a fresh one.
    let old_file = out.path().join("old.bin");
    let old_part = out.path().join("old.bin.mdm.part");
    let old_state = out.path().join("old.bin.mdm.json");
    for path in [&old_file, &old_part, &old_state] {
        std::fs::write(path, b"data").unwrap();
    }
    let fresh_file = out.path().join("fresh.bin");
    std::fs::write(&fresh_file, b"data").unwrap();

    let store = serde_json::json!({
        "version": 1,
        "next_id": 3,
        "downloads": [
            {
                "id": 1,
                "url": "http://example.com/old.bin",
                "output": old_file.to_string_lossy(),
                "file": old_file.to_string_lossy(),
                "state_file": old_state.to_string_lossy(),
                "status": "paused",
                "downloaded": 4,
                "size": 100,
                "created_at": now - 8 * 86_400,
                "updated_at": now - 8 * 86_400
            },
            {
                "id": 2,
                "url": "http://example.com/fresh.bin",
                "output": fresh_file.to_string_lossy(),
                "file": fresh_file.to_string_lossy(),
                "status": "paused",
                "downloaded": 4,
                "size": 100,
                "created_at": now - 3_600,
                "updated_at": now - 3_600
            }
        ]
    });
    std::fs::write(
        data.path().join("downloads.json"),
        serde_json::to_vec_pretty(&store).unwrap(),
    )
    .unwrap();

    let listed = run(data.path(), &["list", "--json"]);
    assert!(
        listed.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&listed.stderr)
    );
    let entries: serde_json::Value = serde_json::from_slice(&listed.stdout).unwrap();
    let entries = entries.as_array().unwrap();
    assert_eq!(entries.len(), 1, "{entries:?}");
    assert_eq!(entries[0]["id"], 2);
    assert!(!old_file.exists());
    assert!(!old_part.exists());
    assert!(!old_state.exists());
    assert!(fresh_file.exists());
    let diag = std::fs::read_to_string(data.path().join("diag.jsonl")).unwrap();
    assert!(diag.contains("cleanup.expired"), "{diag}");
}
