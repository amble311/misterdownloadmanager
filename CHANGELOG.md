# Changelog

## 0.8.0

- Support bare URLs: `mdm <URL>` is treated as `mdm get <URL>` (global options may precede it).
- Migrate legacy `errors.log` / `errors.log.1` entries into `errors/` reports automatically and remove the old files.
- Breadcrumbs now only contain events before the error (the error report is written before its own diagnostic event).
- A paused download that is not resumed for 7 days is cleaned up automatically (partial file, resume state and list entry), recording a `cleanup.expired` diagnostic event.
- `command.finish` now records `outcome: paused` when a download was paused with Ctrl+C / `mdm pause`.

## 0.7.0

- Add a unified diagnostic event stream in `diag.jsonl` (rotated to `diag.jsonl.1`, recent events kept in memory) covering command lifecycle, download start/done/failed/paused/resume/fallback, config saves, pauses, CLI rejections, command failures and panics.
- Rework error collection into structured reports under `errors/`: deduplicated by signature with an accumulated `count`, carrying version/OS/arch/working directory, context, backtrace and breadcrumb events, redacted before writing (URL passwords, tokens, cookies, secrets) and capped at 100 reports.
- Extend `mdm errors` output with counts and context/breadcrumbs via `--json`; `--clear` also clears the diagnostic stream. `mdm info` now reports the error reports folder and the diagnostic stream path.
