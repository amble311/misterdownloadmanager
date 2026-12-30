# `crates/engine/tests/drive.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用实验室假 Drive 服务测试 Google Drive 链接下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 靠 Options.hosts 把 Google 主机指向 127.0.0.1 的实验室端口
- 故障场景由 Faults::parse 字符串驱动，需与服务器行为一致
- 登录态用固定 SID/HSID cookie 模拟

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
