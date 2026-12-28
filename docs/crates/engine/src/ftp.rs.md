# `crates/engine/src/ftp.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现 FTP/FTPS 下载：多连接分段取回、控制会话复用与代理支持

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 分段靠 SIZE/MDTM + REST/RETR，首连接从 0 开始，后续连接续传
- 被动模式默认（EPSV 优先，否则 PASV），关闭 ftp_passive 时走 PORT/EPRT
- 仅经 SOCKS 代理，不走 HTTP 代理；ftps:// 隐式 TLS 暂不能经代理

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
