# `crates/labserver/src/github.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 搭建假 GitHub：API 限流、release 页面与资源重定向

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- release 文件取自 --files DIR 的 gh/<owner>/<repo>/<tag>/ 布局，LATEST 记录最新 tag
- API 一律 403 并带 x-ratelimit-remaining: 0，用于测试限流处理
- 缺失文件返回 404，路径需按 NON_ALPHANUMERIC 百分号编码

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
