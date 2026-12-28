# `crates/labserver/src/lulustream.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现假 LuluStream：观看页、质量下载页、表单取链与文件服务

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 按 Host 头区分 SITE/MIRROR/FILES，测试须把 HOSTS 解析到本服务器
- code 前缀决定行为（lab/fla/exp/cap/bad），改动需保持各分支语义
- 表单提交次数按 code 记在服务自身状态，每个 LabServer 重新计数

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
