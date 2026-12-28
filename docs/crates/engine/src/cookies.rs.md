# `crates/engine/src/cookies.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 维护单次下载专用的 Cookie 罐并按浏览器规则发送

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 罐仅在该下载的连接、重定向与预检间共享，且从不落盘
- 一旦走过 HTTPS，后续纯 HTTP 请求不再携带 Cookie
- Secure 仅限 HTTPS；SameSite=None 缺 Secure 会被拒绝

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
