# `crates/engine/tests/web_page.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试网页内容被当作文件时报错而非保存

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 依赖 Options::expected_type 与 labserver 的 content 构造响应
- 断言同时检查返回结果与目标目录内实际文件列表
- retry_delay 设为 50ms 以加快重试路径

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
