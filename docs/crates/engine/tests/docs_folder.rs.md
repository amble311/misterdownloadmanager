# `crates/engine/tests/docs_folder.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用假文档提供者测试经 SAF 文件夹的下载流程

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 授权路径在磁盘上不存在，文件只写在 backing 目录，不得直接按路径写
- 重名时按 Android 规则改名 `name (n).ext`，不得覆盖已有文件
- refuse_decoded 模拟拔盘：`.decoding` 的重命名会被拒绝

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
