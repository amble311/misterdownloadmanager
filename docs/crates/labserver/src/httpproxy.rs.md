# `crates/labserver/src/httpproxy.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现测试用 HTTP 代理：CONNECT 隧道与绝对形式请求的转发与记录

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 普通请求转发时加 Connection: close，保证每个请求落在独立连接并被记录
- HttpProxyConfig::names 指定已知地址的名字，其余名字需解析
- 端口重定向配置会把指定端口转发到另一地址

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
