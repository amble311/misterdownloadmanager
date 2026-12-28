# `crates/engine/tests/mediafire.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用 lab 假 MediaFire 测试 MediaFire 链接下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 必须把 mediafire::HOSTS 映射到 127.0.0.1 才能命中 lab server
- 文件主机地址带过期时间戳，过期后走 repair 页，需按场景构造
- retry_delay 设为 50ms，断言依赖 on_disk 与 resume 辅助模块

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
