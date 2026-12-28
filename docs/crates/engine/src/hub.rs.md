# `crates/engine/src/hub.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 列举 HF 仓库、GitHub release 与共享 Drive 文件夹为待下载包

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 文件路径必须是相对纯名，拒绝 `..`、空名、盘符与设备名
- 下载地址由仓库与文件名本地构造，绝不取自 API 应答
- 分页须来自同一 API，且受 ANSWER_MAX/MAX_PAGES/MAX_FILES 限制

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
