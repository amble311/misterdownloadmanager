# `crates/engine/src/sites/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 10 个文件：识别 archive.org 主机并判定重定向两端是否同一 par…；解析 Google Drive/Docs 链接与页面文本，推导下载…；识别 gofile.io 分享页链接并返回需浏览器取回 等

## 子目录

- （无子目录）

## 文件

| 文件 | 说明 |
| --- | --- |
| [`archive.rs`](./archive.rs.md) | 识别 archive.org 主机并判定重定向两端是否同一 party |
| [`gdrive.rs`](./gdrive.rs.md) | 解析 Google Drive/Docs 链接与页面文本，推导下载地址 |
| [`gofile.rs`](./gofile.rs.md) | 识别 gofile.io 分享页链接并返回需浏览器取回 |
| [`itch.rs`](./itch.rs.md) | 解析 itch.io 页面与下载地址，提取签名文件链接 |
| [`lulustream.rs`](./lulustream.rs.md) | 改写 LuluStream 观看链接并经页面表单取文件地址 |
| [`mediafire.rs`](./mediafire.rs.md) | ! MediaFire (#952). A file's page (`www.mediafire.com/file/<key>/<name>/file`) holds its ! download button, whose address (`download<N>.mediafire.com/<ticket>/<… |
| [`mod.rs`](./mod.rs.md) | ! Sites whose links aren't the file's own address (#34): a Google Drive link leads to Drive's ! viewer, not to the file. `download::get` asks these hooks on its… |
| [`rapidgator.rs`](./rapidgator.rs.md) | 解析 Rapidgator 文件页，提取并刷新其下载直链 |
| [`samefile.rs`](./samefile.rs.md) | 在页面文本中按形状找出与过期下载地址同文件的候选链接 |
| [`wetransfer.rs`](./wetransfer.rs.md) | 解析 WeTransfer 链接并向其 API 取文件直链后下载 |

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
