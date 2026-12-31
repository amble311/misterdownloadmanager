# `crates/mdm/tests/cli.rs`

> 所属目录：[`crates/mdm/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 以真实 mdm 二进制对实验室服务器做端到端测试

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- run() 清空代理相关环境变量并设 MDM_DATA_DIR，避免继承宿主配置
- 断言依赖 downloads.json 的首条记录结构
- `errors_are_collected_and_can_be_read_and_cleared` 覆盖下载/命令/参数错误收集与清空；`errors_are_deduped_redacted_and_carry_breadcrumbs` 覆盖去重计数、环境/面包屑、URL 密码脱敏与 diag.jsonl 事件流；`bare_url_without_get_is_downloaded`、`legacy_error_log_is_migrated`、`expired_paused_downloads_are_cleaned_up` 覆盖裸 URL、旧日志迁移与 7 天暂停自动清理；暂停测试断言 `outcome: paused`
- 需 multi_thread 运行时与至少两个 worker 才能跑通

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
