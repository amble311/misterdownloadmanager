# `crates/labserver/src/debrid.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现供测试用的假 Real-Debrid API 与文件主机

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 令牌约定：good 为付费、free 为免费、at- 为设备流令牌
- 错误响应须为 {"error","error_code"} 并带对应 HTTP 状态
- hoster.test 需解析不到，直链指向 lab 的 /gen 路径

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
