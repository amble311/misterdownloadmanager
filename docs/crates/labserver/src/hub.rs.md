# `crates/labserver/src/hub.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 搭建假的 Hugging Face 与 GitHub API，供 Link grabber 包下载测试

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- HF 在 /hub/hf/（API 在 api/），GitHub API 在 /hub/ghapi/、站点在 /hub/gh/
- gated 仓库需 Authorization: Bearer hf_lab，否则 401；tree 含敌意路径（../、绝对、盘符、CON、反斜杠）
- lab/busy 返回 429 带 RateLimit 头，repos/busy/* 返回 403 且配额为 0；bad/corrupt.bin 的 SHA-256 故意错误

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
