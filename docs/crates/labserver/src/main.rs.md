# `crates/labserver/src/main.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 解析命令行参数并启动 lab 测试服务器

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- ftp/ftp_tls/ftp_login/ftp_rate 均 requires = "ftp"，缺 --ftp 会报错
- CLI 的 faults 是默认值，单个 URL 的 query 参数可覆盖
- FTP TLS 证书由启动时生成的测试 CA 签发，客户端需显式信任

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
