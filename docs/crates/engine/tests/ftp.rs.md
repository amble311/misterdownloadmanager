# `crates/engine/tests/ftp.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用 lab FTP 服务器端到端验证 FTP/FTPS 下载并逐字节校验文件

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 测试需把服务器测试 CA 加入 extra_roots，并把 localhost 映射到 127.0.0.1
- retry_delay 调小以加快重试；校验按 seed 与生成器内容比对
- 请求可带自定义 HeaderMap（如 Authorization）用于凭据来源用例

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
