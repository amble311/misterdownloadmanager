# `crates/labserver/src/growth.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 以 SCALE 倍输入对比耗时，判定工作量的增长阶

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- SCALE=16、LIMIT=3.0：线性约 1，n log n 约 1.4，平方约 16
- 两侧交错运行、取最快一次，机器停顿只会加时间不会减
- 超限时会重试，但至少跑 MIN_ROUNDS 次；不要改成固定墙钟上限

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
