# `crates/mdm/src/download.rs`

> 所属目录：[`crates/mdm/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 用引擎执行下载并解析代理、DNS 等网络选项

## 关键符号

- `drive(ctx, id, dl)`：下载生命周期事件（`download.start` / `download.done` / `download.paused` / `download.failed` / `download.cancel-requested` / `download.checksum-mismatch` / `download.size-unchecked`）与失败报告（含 `downloaded`/`size`/`connections`/`status` 上下文）
- `resume_one`：记录 `download.resume`，无恢复状态时记录 `download.restart` 回退事件
- `was_paused()`：进程内 `PAUSED` 原子标记，在 Ctrl+C / pause 导致下载暂停时置位，供 `command.finish` 输出 `outcome: paused`

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 代理密码只从 MDM_PROXY_PASSWORD 读取，命令行不接受密码
- DEFAULT_PROXY 为 "system"，未指定时跟随系统代理
- Ending::Paused 需让本次运行停止处理剩余 URL
- 失败路径先写 `ErrorEntry::download` 报告再写 `download.failed` 诊断事件（保证面包屑只含出错前事件）；URL 先 `set_password(None)` 再记录

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
