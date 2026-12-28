# `crates/engine/tests/lulustream.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试 LuluStream 链接下载：假站点、质量表单与过期链接

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- HOSTS 需映射到 127.0.0.1 的 lab 端口，地址用 at() 拼装
- 下载结果落在 tempfile 目录，断言依赖 Outcome/Refusal 与 Error
- retry_delay 设小值以适配测试中的重试

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
