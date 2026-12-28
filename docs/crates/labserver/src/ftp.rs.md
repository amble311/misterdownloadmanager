# `crates/labserver/src/ftp.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现测试用 FTP/FTPS 服务器，提供确定性文件与目录

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- FtpTls 三种模式：None、Explicit(AUTH TLS 后才可 USER)、Implicit(首字节即 TLS)
- 文件内容与 HTTP 的 /gen 共用 content 模块，改生成规则会同时影响两者
- 并发发送文件数由原子计数暴露给测试断言，勿在数据连接路径漏计

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
