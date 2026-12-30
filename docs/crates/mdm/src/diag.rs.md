# `crates/mdm/src/diag.rs`

> 所属目录：[`crates/mdm/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 诊断事件流：把关键操作、外部调用失败、回退、中止、崩溃等事件以 JSONL 追加到数据目录 `diag.jsonl`，达到 2 MiB 滚动到 `diag.jsonl.1`
- 内存保留最近 32 条事件，供错误报告附出错前的面包屑（内存为空时回退读取磁盘尾部）
- 写入前统一脱敏：URL 密码、`password/token/secret/cookie/authorization` 等键值

## 关键符号

- `DIAG_FILE`：`diag.jsonl`；`BREADCRUMB_LIMIT`：20
- `Event`：`time`、`kind`（operation/external/retry/fallback/abort/crash/error/warning）、`event`、`message`、`data`
- `Event::operation/external/retry/fallback/abort/crash/error/warning`、`with_data`
- `record(dir, &Event)` / `record_ignored`（永不因 I/O 失败影响命令）、`read(dir)`、`recent(limit)`、`breadcrumbs(dir, limit)`、`clear(dir)`
- `redact(&str)` / `redact_json(&mut Value)`：写入前脱敏；`redact_url_credentials`、`redact_sensitive`、`is_sensitive_key`

## 相关测试

- `crates/mdm/src/diag.rs` 内联测试：`redacts_passwords_tokens_and_cookies`、`redacts_json_values_and_sensitive_keys`、`records_reads_and_clears_events`、`rotation_keeps_the_previous_stream`
- `crates/mdm/tests/cli.rs`：`errors_are_deduped_redacted_and_carry_breadcrumbs`（校验 `diag.jsonl` 存在、事件可解析且不含 URL 密码）

## 修改时注意

- `record_ignored` 不能改为抛错；`record` 只在返回 `io::Result` 中报告写入失败
- 内存 `RECENT` 为进程级静态队列，按队列上限淘汰最旧事件
- `redact` 为保守替换：敏感键后的值在 `:` 时替换到行尾，在 `=` 时替换到空白/`&`/`;`/`,` 等分隔符
- 新增事件类别时在 `Event` 构造器中扩展 `kind` 并同步文档

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
