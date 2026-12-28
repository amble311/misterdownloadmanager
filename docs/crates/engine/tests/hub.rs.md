# `crates/engine/tests/hub.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试 hub 包列举与下载：HF 仓库、GitHub release/tag 经 labserver 假 API

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- Apis 的 hf/gh_api/gh 三个地址必须由 LabServer 的 /hub/... 路径拼出
- 列举走 hub::list_from(source, apis, headers, opts)，改动签名需同步本测试
- 恶意路径文件应被排除且从不请求，摘要不符要报错而非完成

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
