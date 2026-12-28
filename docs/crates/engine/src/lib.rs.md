# `crates/engine/src/lib.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 声明引擎各模块并对外重导出公共 API

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- kept 与 sparse 是私有模块，外部只能经由 download 等模块使用
- html 公开是为 fuzz 目标；slowdisk 标了 #[doc(hidden)]
- 新增公共类型需同步加入这里的 pub use 列表

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
