# `crates/engine/src/sparse.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 将大文件标记为稀疏以避免 NTFS 零填充

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- MIN_SIZE 5 MiB 以下不做稀疏处理
- set() 在不支持的文件系统上返回 false，下载按原路径继续
- 含 unsafe 的 DeviceIoControl 调用；须在 set_len 之前标记，写完后再清除

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
