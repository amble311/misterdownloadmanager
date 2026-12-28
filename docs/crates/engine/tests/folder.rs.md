# `crates/engine/tests/folder.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用 labserver 造的目录树测试文件夹读取与下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- read 返回 Read::Folder 或 Read::Page，测试里遇到 Page 直接 panic
- 路径断言按 folders 拼接并对末段做百分号解码，顺序即发现顺序
- Options 用 50ms retry_delay，改动默认值可能影响这些用例

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
