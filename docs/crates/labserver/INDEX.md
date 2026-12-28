# `crates/labserver/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 32 个文件（3 个子目录）：按 (seed, offset) 确定性生成文件字节与媒体文件头；为 feed 页面的 video 建 MediaSource 并按…；模拟播放器拉取流清单、播放列表与分片以产生网络流量 等

## 子目录

| 子目录 | 文件数（含子目录） | 职责 | 明细 |
| --- | --- | --- | --- |
| `assets/` | 5 | 共 5 个文件：为 feed 页面的 video 建 MediaSource 并按…；模拟播放器拉取流清单、播放列表与分片以产生网络流量 等 | [`INDEX.md`](./assets/INDEX.md) |
| `src/` | 25 | 共 25 个文件：按 (seed, offset) 确定性生成文件字节与媒体文件头；模拟 debrid 服务的种子添加、轮询与文件链接接口；实现供测试用的假 Real-Debri… | [`INDEX.md`](./src/INDEX.md) |
| `tests/` | 1 | 共 1 个文件：用真实 HTTP 客户端对运行中的 labserver 做端到端测试 | [`INDEX.md`](./tests/INDEX.md) |

## 文件

| 文件 | 说明 |
| --- | --- |
| [`Cargo.toml`](./Cargo.toml.md) | （待补充：该文件的职责） |

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
