# `crates/labserver/src/zip.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 在内存中构造测试用 ZIP 归档供服务器端解压测试

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- end_of 按 len-22-COMMENT.len() 定位结束记录，改 COMMENT 需同步
- 用 OnceLock 缓存以保证每次字节一致；含 zip64/hostile/overlap/bigdir 变体
- 加密与 BZIP2 条目、越界路径名、CRC 不符等条目应被拒绝

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
