# `crates/engine/src/disk.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 下载前检查目标卷的可用空间与文件系统

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- MARGIN(128MiB) 是文件之外必须保留的余量，FAT32 上限 4GiB−1
- 卷探测受 PROBE_TIMEOUT(5s) 限制，超时则跳过检查（网络盘可能卡住）
- 各平台可用空间语义不同：Windows 配额、Linux f_bavail、macOS 含可清除空间

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
