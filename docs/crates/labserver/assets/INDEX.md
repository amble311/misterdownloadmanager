# `crates/labserver/assets/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 5 个文件：为 feed 页面的 video 建 MediaSource 并按…；模拟播放器拉取流清单、播放列表与分片以产生网络流量 等

## 子目录

- （无子目录）

## 文件

| 文件 | 说明 |
| --- | --- |
| [`clicknload.html`](./clicknload.html.md) | （待补充：该文件的职责） |
| [`feed.js`](./feed.js.md) | 为 feed 页面的 video 建 MediaSource 并按播放器方式拉取内容 |
| [`page.css`](./page.css.md) | （待补充：该文件的职责） |
| [`picture.webp`](./picture.webp.md) | 二进制文件（不解析内容） |
| [`stream.js`](./stream.js.md) | 模拟播放器拉取流清单、播放列表与分片以产生网络流量 |

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
