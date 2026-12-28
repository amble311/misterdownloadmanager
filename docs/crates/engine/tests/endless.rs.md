# `crates/engine/tests/endless.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试无长度、不支持 Range 的无限响应的停止与保留行为

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- Download::keep 就地结束并把已到达内容当作完成文件；其余下载按 Pause 停止以便续传
- 用 PATIENCE(60s) 轮询快照而非固定 sleep，慢机器上勿缩短
- until() 在 Done/Failed/Cancelled 时立即断言失败，新增状态需同步该匹配

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
