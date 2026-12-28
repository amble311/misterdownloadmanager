# `crates/engine/src/kept.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 挑选磁盘上已有字节与新地址副本比对的范围

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- pieces 只取 cursor > start 的段，并把相邻区间合并成连续 run
- 超过 WHOLE(8 MiB) 后按 32 处 × 128 KiB 均匀采样，总量约 4 MiB
- 每段长度受 cap（Options::request_cap）限制，失败请求会重试

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
