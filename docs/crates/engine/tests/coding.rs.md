# `crates/engine/tests/coding.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试服务器 Content-Encoding 文件的下载与落盘行为

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 依赖 LabServer 的故障注入与 content::fill 生成测试数据
- retry_delay 调小以加快重试相关用例
- 断言多通过 Snapshot 事件文本与临时目录内容

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
