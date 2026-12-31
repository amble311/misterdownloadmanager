# `crates/mdm/src/errors.rs`

> 所属目录：[`crates/mdm/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 结构化错误报告：把下载失败、命令失败、参数解析失败与 panic 写入数据目录 `errors/<seq>-<hash>.json`，供 `mdm errors` 读取
- 同类错误按签名（kind + location + 数字归一化后的 message）去重并累加 `count`
- 报告附带版本 / OS / 架构 / 工作目录、context、backtrace 与出错前诊断事件面包屑；写入前统一脱敏；最多保留 100 份（淘汰最旧）

## 关键符号

- `REPORTS_DIR`：`errors`
- `Environment` / `Environment::current()`：版本（`CARGO_PKG_VERSION`）、`std::env::consts::OS/ARCH`、cwd
- `ErrorEntry`：`time`、`first_seen`、`kind`、`message`、`signature`、`count`、`id`、`command`、`url`、`path`、`location`、`backtrace`、`environment`、`context`、`breadcrumbs`
- `ErrorEntry::command/cli/download/panic/with_context`
- `dir(data)`：错误报告目录；`record` / `record_ignored`（写报告，后者吞掉 I/O 错误）
- `read(data)` / `clear(data)`：读取全部报告（按文件名序号升序）；清空报告并清理旧版 `errors.log*`
- `migrate_legacy(data)`：把旧版 `errors.log.1` / `errors.log` 的记录转为报告后删除旧文件，写报告失败时保留旧文件
- `signature_of`：错误签名；`fnv1a_hex`：签名到文件名的哈希
- `install_panic_hook(data)`：先写 panic 报告（面包屑不含本次崩溃事件）再记录 `crash` 诊断事件，最后调用原 hook

## 相关测试

- `crates/mdm/src/errors.rs` 内联测试：`records_reads_and_clears`、`dedupes_by_signature_and_counts`、`redacts_before_writing`、`caps_the_number_of_reports`、`reports_carry_breadcrumbs`、`migrates_the_legacy_log`、`panic_hook_records_a_panic`
- `crates/mdm/tests/cli.rs`：`errors_are_collected_and_can_be_read_and_cleared`、`errors_are_deduped_redacted_and_carry_breadcrumbs`、`legacy_error_log_is_migrated`

## 修改时注意

- 错误收集不得影响命令输出与退出码；`record_ignored` 吞掉写入错误
- 新增字段需带 `#[serde(default)]` 以兼容已写入的报告 JSON
- 签名会把数字串归一化为 `#`，不同 id 的同类错误会合并到同一报告
- 报告写入走临时文件 + rename（Windows 先删目标再 rename）
- 脱敏由 `diag::redact` / `diag::redact_json` 负责；新增敏感字段时在 `prepare` 中调用

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
