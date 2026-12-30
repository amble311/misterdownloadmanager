# Changelog

## 0.7.0

- Add a unified diagnostic event stream in `diag.jsonl` (rotated to `diag.jsonl.1`, recent events kept in memory) covering command lifecycle, download start/done/failed/paused/resume/fallback, config saves, pauses, CLI rejections, command failures and panics.
- Rework error collection into structured reports under `errors/`: deduplicated by signature with an accumulated `count`, carrying version/OS/arch/working directory, context, backtrace and breadcrumb events, redacted before writing (URL passwords, tokens, cookies, secrets) and capped at 100 reports.
- Extend `mdm errors` output with counts and context/breadcrumbs via `--json`; `--clear` also clears the diagnostic stream. `mdm info` now reports the error reports folder and the diagnostic stream path.
