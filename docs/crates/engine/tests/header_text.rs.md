# `crates/engine/tests/header_text.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 验证含非 ASCII 字符的头值在自有连接与浏览器式连接上逐字节送达

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 测试用本地 TcpListener 服务器按范围给文件并记录原始请求头字节
- 含非 ASCII 的 ETag 用于断点续传（ResumeState）场景
- 断言按头名取出各请求的值，缺失时为 None

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
