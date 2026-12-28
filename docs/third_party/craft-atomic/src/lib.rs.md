# `third_party/craft-atomic/src/lib.rs`

> 所属目录：[`third_party/craft-atomic/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 提供崩溃安全的原子文件替换写入引擎

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 临时文件必须与目标同目录，失败时目标保持原字节并清理暂存文件
- 崩溃会留下孤儿暂存文件，需调用方用 sweep_temp_files 清理
- crate 级 deny 了 unwrap/expect/panic 等，新增代码不得引入

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
