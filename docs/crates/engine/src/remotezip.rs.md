# `crates/engine/src/remotezip.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 通过 Range 请求列举并抓取远端 ZIP 中的单个文件

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 所有服务器数据按不可信处理：受 MAX_DIRECTORY/MAX_ENTRIES/MAX_NAME 限制
- 条目重叠、头部与中央目录不一致、解压字节数或 CRC-32 不符都要拒绝
- 仅支持 Stored 与 Deflate；非相对普通路径名不出现在列表中

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
