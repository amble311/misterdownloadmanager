# `crates/labserver/src/socks.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现测试用 SOCKS5/4/4a 代理并记录转发连接

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 配置 login 时 SOCKS5 需登录，SOCKS4 直接拒绝
- by_name 区分代理解析与客户端解析，names 命中则不走 DNS
- SocksRequest 的 ok 表示登录与连接均通过

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
