# `crates/engine/tests/support/resume.rs`

> 所属目录：[`crates/engine/tests/support/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 计算续传时已落盘字节的测试辅助函数

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- Range 头按 bytes=a-b 解析，b 为闭区间需 +1；无 Range 时取 saved.size
- 待取字节按各 segment 的 cursor..end 与区间求交集累加
- 重复请求字节数受机器负载影响，不应断言服务器总量

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
