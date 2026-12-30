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
| [`faults.rs`](./faults.rs.md) | 定义并解析故障注入配置（限速、并发、断连） |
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
| [`rapidgator.rs`](./rapidgator.rs.md) | 模拟 Rapidgator 的文件页与限时下载链接供引擎测试 |
| [`server.rs`](./server.rs.md) | 实现测试用 HTTP 服务：生成文件、Range、请求日志与故障注入 |
| [`socks.rs`](./socks.rs.md) | 实现测试用 SOCKS5/4/4a 代理并记录转发连接 |
| [`streams.rs`](./streams.rs.md) | 生成 HLS/DASH 自适应流清单与分片供浏览器测试 |
| [`tree.rs`](./tree.rs.md) | 构造测试用的假目录树并按 HTTP/FTP 风格列出条目 |
| [`wetransfer.rs`](./wetransfer.rs.md) | 搭建假 WeTransfer 站点，模拟短链、页面与签名地址 API |
| [`zip.rs`](./zip.rs.md) | 在内存中构造测试用 ZIP 归档供服务器端解压测试 |

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
