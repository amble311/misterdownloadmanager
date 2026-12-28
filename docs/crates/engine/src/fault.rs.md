# `crates/engine/src/fault.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 把网络失败归类为可被人理解与处理的故障类型

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- of_engine 对非网络错误（磁盘、引擎自述的拒绝）返回 None，调用方需处理 None
- Fault::Status 携带 HTTP 状态码，其余变体不带数据
- 分类依据错误及其 cause 链，新增 Error 变体需同步映射

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
