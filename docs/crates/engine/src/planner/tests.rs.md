# `crates/engine/src/planner/tests.rs`

> 所属目录：[`crates/engine/src/planner/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 校验分片规划器分配结果的不变量与顺序模式行为

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- check_invariants 要求分片连续、start≤cursor≤reserved≤end、无空段
- 同一 worker 不得持有两个分片，分片总长须等于 size()
- 顺序模式下从队首取下一块，且所有连接持续有活干

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
