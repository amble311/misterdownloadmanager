# `crates/engine/src/state.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 读写下载续传状态文件 <file>.mdm.json

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- VERSION 不匹配的状态一律拒绝
- 刻意不保存请求头（cookie/authorization），续传需重新提供
- legacy validator 字段只读一次并迁移到 validators，序列化时跳过

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
