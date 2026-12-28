# `crates/engine/tests/itch.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试 itch.io 下载流程：假站点、按钮取址、地址 403 与页面来源

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- USES 需覆盖取址、两条连接与一次额外请求，SIZE 更大时也要够用
- HOSTS 需映射到 127.0.0.1，max_connections 与 retry_delay 影响重试断言
- Options::page 决定下载起始标签页，未给时行为不同

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
