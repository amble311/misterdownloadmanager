# `crates/engine/tests/drive_folder.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试共享 Google Drive 文件夹的列举与下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- Google 域名需经 Options.hosts 解析到 lab server 才能跑通
- 文件夹链接由 drive::folder_id 与 lab 端口拼出，改动 ID 规则要同步
- 私有文件夹靠 COOKIE 头模拟登录，恶意名称不得被请求

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
