# `crates/engine/src/sites/gofile.rs`

> 所属目录：[`crates/engine/src/sites/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 识别 gofile.io 分享页链接并返回需浏览器取回

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 仅 http/https 且主机名大小写不敏感匹配 gofile.io/www
- 路径须为 /d/<非空 id>，其余地址返回 None 照常下载
- Refusal 的 site 字段固定为 "gofile"

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
