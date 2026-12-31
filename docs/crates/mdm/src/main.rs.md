# `crates/mdm/src/main.rs`

> 所属目录：[`crates/mdm/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现 mdm 终端下载器的命令行入口与子命令调度

## 关键符号

- `is_bare_url` / `normalize_args`：首个位置参数是受支持 URL 时在 clap 解析前插入 `get` 子命令
- `main()`：CLI 解析先写 cli 报告再写 `cli.rejected` 事件；成功解析后调用 `errors::migrate_legacy` 并写 `command.start`，`run` 成功写 `command.finish`（暂停时为 `outcome: paused`），失败先写 `ErrorEntry::command` 报告再写 `command.failed` 事件，上下文含 argv/json/data_dir
- `cmd_errors`：读取/清空错误报告；`--clear` 同时清理 `diag.jsonl`；人类输出显示 `count`（`xN`）
- `cmd_info`：输出 `errors_dir`（`errors/` 目录）与 `diag_log`（`diag.jsonl`）
- `cmd_pause` / `cmd_config` / `delete_files`：写入 `pause.requested`、`config.saved`、`pause.timeout`、`file.delete-failed` 事件
- `PAUSED_RETENTION_SECS`（7 天）、`cleanup_expired_paused`、`try_cleanup_expired_paused`：`run` 开头自动清理超期 paused 记录及其 part/dest/state 文件，写 `cleanup.expired` 事件，失败写 `cleanup.failed` 警告

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 子命令集合（get/list/status/pause/resume/remove/clean/config/errors/info）需与 store 的持久化记录保持一致
- 存在全局 JSON 输出开关，输出为每行一个对象，改动时勿破坏行分隔格式
- 裸 URL 改写只针对受 `mdm_engine::supported` 支持的地址；`mdm` 后首个非选项参数才判断
- 自动清理必须为 best-effort：失败只记录 `cleanup.failed`，不影响当前命令；只删除 `status == paused` 且超过 7 天的记录
- 错误收集通过 `errors::record_ignored` 与 `diag::record_ignored` 完成，不得改变命令输出或退出码；`mdm errors --clear` 之后 `main` 的 `command.finish` 会重新创建 `diag.jsonl`
- 代理默认跟随系统设置，可被 config --proxy 或 get --proxy 覆盖

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
