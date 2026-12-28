# `crates/engine/src/agent.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 决定 MDM 对外发送的 User-Agent 取值

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 优先级：Options 指定或浏览器交接的 UA > automatic > fallback
- IE11_USER_AGENT 保留用于旧设置与 #372 重试场景
- remember_own/own_for 按会话记住只接受 MDM 自身 UA 的主机

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
