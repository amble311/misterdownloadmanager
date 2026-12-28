# `crates/engine/tests/e2e.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 端到端测试：引擎从带故障的 labserver 下载并逐字节校验文件

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- content_len 以 4 MiB 分块比对，避免整文件一次性分配在 32 位测试进程里失败
- SETTLE(20s) 等待服务器日志收录全部请求，勿改成固定短睡眠
- resume 辅助模块经 #[path = "support/resume.rs"] 引入，改动需同步该文件

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
