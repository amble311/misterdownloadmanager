# `crates/engine/tests/wetransfer.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试 WeTransfer 链接经实验室假服务下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 通过 Options.hosts 把 WeTransfer 域名指向 127.0.0.1
- 校验内容用 content::fill(wetransfer::seed(id), …) 逐字节比对
- 复用 support/resume.rs 的 on_disk 辅助，故障由 Faults::parse 注入

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
