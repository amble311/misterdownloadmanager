# `crates/engine/tests/support/fake_dns.rs`

> 所属目录：[`crates/engine/tests/support/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 提供测试用的最小 TCP DNS 应答服务

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 仅支持明文 TCP DNS；*.mdm.test 返回 127.0.0.1，其余 NXDOMAIN
- 静默模式下不应答任何查询
- 报文手工解析，长度不足或格式异常时返回 None

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
