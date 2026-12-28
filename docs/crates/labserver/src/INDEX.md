# `crates/labserver/src/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 25 个文件：按 (seed, offset) 确定性生成文件字节与媒体文件头；模拟 debrid 服务的种子添加、轮询与文件链接接口；实现供测试用的假 Real-Debrid API 与文件主机 等

## 子目录

- （无子目录）

## 文件

| 文件 | 说明 |
| --- | --- |
| [`content.rs`](./content.rs.md) | 按 (seed, offset) 确定性生成文件字节与媒体文件头 |
| [`debrid_torrents.rs`](./debrid_torrents.rs.md) | 模拟 debrid 服务的种子添加、轮询与文件链接接口 |
| [`debrid.rs`](./debrid.rs.md) | 实现供测试用的假 Real-Debrid API 与文件主机 |
| [`drive.rs`](./drive.rs.md) | 实现测试用的假 Google Drive 服务与页面 |
| [`faults.rs`](./faults.rs.md) | ! Fault injection settings. One representation for both the server default (`--faults`) and ! per-URL overrides (query string): `rate=100000&max_conns=2&drop_af… |
| [`feeds.rs`](./feeds.rs.md) | ! RSS feeds for the app's RSS tests (#39): a made-up show's feed (RSS 2.0 or Atom) that grows ! episode by episode, and a feed of the `.torrent` files in a fold… |
| [`ftp.rs`](./ftp.rs.md) | 实现测试用 FTP/FTPS 服务器，提供确定性文件与目录 |
| [`github.rs`](./github.rs.md) | 搭建假 GitHub：API 限流、release 页面与资源重定向 |
| [`growth.rs`](./growth.rs.md) | 以 SCALE 倍输入对比耗时，判定工作量的增长阶 |
| [`h264.rs`](./h264.rs.md) | 生成最小 H.264 画面流供实验室 HLS 视频轨使用 |
| [`httpproxy.rs`](./httpproxy.rs.md) | 实现测试用 HTTP 代理：CONNECT 隧道与绝对形式请求的转发与记录 |
| [`hub.rs`](./hub.rs.md) | 搭建假的 Hugging Face 与 GitHub API，供 Link grabber 包下载测试 |
| [`itch.rs`](./itch.rs.md) | 实现假 itch.io 服务：按 Host 区分站点，页面/下载页/文件地址与限流 |
| [`lib.rs`](./lib.rs.md) | 声明 labserver 各假站点模块并重导出 Faults 与服务器类型 |
| [`lulustream.rs`](./lulustream.rs.md) | 实现假 LuluStream：观看页、质量下载页、表单取链与文件服务 |
| [`main.rs`](./main.rs.md) | 解析命令行参数并启动 lab 测试服务器 |
| [`mediafire.rs`](./mediafire.rs.md) | 实现供引擎测试用的假 MediaFire 站点 |
| [`pages.rs`](./pages.rs.md) | ! Web pages for the browser extension's tests (tools/extension/e2e.mjs): `/page` (links, videos, ! audio, adaptive streams; optionally under a strict Content-Se… |
| [`rapidgator.rs`](./rapidgator.rs.md) | ! A fake Rapidgator for the engine's tests. Its host names are told apart by the `Host` header ! (the tests resolve them to the lab server, `HOSTS`), and each a… |
| [`server.rs`](./server.rs.md) | ! The lab HTTP server: generated files with Range support, a request log, and fault injection. ! ! Routes (every parameter is listed by `GET /`, [`HELP`]): ! -… |
| [`socks.rs`](./socks.rs.md) | ! A SOCKS proxy for the tests (#1558): SOCKS5 (with or without a user name and password), ! SOCKS4 and SOCKS4a. It records where each connection asked to go, a… |
| [`streams.rs`](./streams.rs.md) | ! Adaptive streams for the browser tests: an HLS master playlist with two video variants and an ! audio rendition, and a DASH manifest with the same tracks (and… |
| [`tree.rs`](./tree.rs.md) | ! Folders for Link grabber's folder tests (#1774): made-up trees of folders and generated ! files, listed as web servers list a folder (`/idx/{style}/{tree}/…`,… |
| [`wetransfer.rs`](./wetransfer.rs.md) | ! A fake WeTransfer for the engine's tests (#2706). Its host names are told apart by the `Host` ! header (the tests resolve them to the lab server, `HOSTS`), an… |
| [`zip.rs`](./zip.rs.md) | ! ZIPs for the tests of taking files out of a ZIP on its server (#1775): made in memory, the ! same bytes every time, served whole or in parts (`/zip/{name}`),… |

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
