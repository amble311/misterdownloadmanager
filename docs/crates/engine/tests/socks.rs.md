# `crates/engine/tests/socks.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试经 SOCKS5/4 代理下载 HTTP 与 FTP 内容

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- NAME=lab.test 仅由代理解析，本机解析需 Options::hosts
- Proxy::Manual 的 http/https 需同时置 true，与 Options 默认一致
- socks5h/socks4a 走代理解析，socks5/socks4 需本机先解析出地址

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
