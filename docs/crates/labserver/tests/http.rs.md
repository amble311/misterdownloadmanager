# `crates/labserver/tests/http.rs`

> 所属目录：[`crates/labserver/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用真实 HTTP 客户端对运行中的 labserver 做端到端测试

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 日志在响应体 drop 后才写入，断言前需用 wait_log 轮询等待
- 期望字节由 content::fill 计算，生成算法改动会影响这些断言
- 每个用例通过 Faults::parse 配置故障注入

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
