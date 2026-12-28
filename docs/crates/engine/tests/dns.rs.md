# `crates/engine/tests/dns.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 端到端验证自定义 DNS 与网卡绑定下的下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 通过 #[path] 引入 support/fake_dns.rs 的假 DNS
- mdm.test 由假 DNS 解析到 127.0.0.1，系统 DNS 不认
- 测试 Options 关闭 fallback 并限制重试次数与延迟

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
