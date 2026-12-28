# `crates/engine/tests/memory.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 验证下载在磁盘落后时占用的内存有上界

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 用 #[global_allocator] 计数分配，该测试进程不能与其他测试并发分配
- HOLD_STEADY/HOLD_MAX 复制引擎常量，引擎改动需同步更新
- 需取 slowdisk 的闸门模拟磁盘卡住，且服务器不限速以制造大 chunk

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
