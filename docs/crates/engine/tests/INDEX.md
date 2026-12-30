# `crates/engine/tests/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 50 个文件（2 个子目录）：测试被 bot 检查拒绝后改用浏览器式连接重试下载；JSON 配置 / 数据文件；提供测试用的最小 TCP DNS 应答服务 等

## 子目录

| 子目录 | 文件数（含子目录） | 职责 | 明细 |
| --- | --- | --- | --- |
| `data/` | 17 | 共 17 个文件（1 个子目录）：JSON 配置 / 数据文件；JSON 数据文件 等 | [`INDEX.md`](./data/INDEX.md) |
| `support/` | 2 | 共 2 个文件：提供测试用的最小 TCP DNS 应答服务；计算续传时已落盘字节的测试辅助函数 | [`INDEX.md`](./support/INDEX.md) |

## 文件

| 文件 | 说明 |
| --- | --- |
| [`browserlike.rs`](./browserlike.rs.md) | 测试被 bot 检查拒绝后改用浏览器式连接重试下载 |
| [`coding.rs`](./coding.rs.md) | 测试服务器 Content-Encoding 文件的下载与落盘行为 |
| [`dns.rs`](./dns.rs.md) | 端到端验证自定义 DNS 与网卡绑定下的下载 |
| [`docs_folder.rs`](./docs_folder.rs.md) | 用假文档提供者测试经 SAF 文件夹的下载流程 |
| [`drive_folder.rs`](./drive_folder.rs.md) | 测试共享 Google Drive 文件夹的列举与下载 |
| [`drive.rs`](./drive.rs.md) | 用实验室假 Drive 服务测试 Google Drive 链接下载 |
| [`e2e.rs`](./e2e.rs.md) | 端到端测试：引擎从带故障的 labserver 下载并逐字节校验文件 |
| [`endless.rs`](./endless.rs.md) | 测试无长度、不支持 Range 的无限响应的停止与保留行为 |
| [`fault.rs`](./fault.rs.md) | 用本机服务器与假 DNS 测试请求失败类型的判定 |
| [`folder.rs`](./folder.rs.md) | 用 labserver 造的目录树测试文件夹读取与下载 |
| [`ftp.rs`](./ftp.rs.md) | 用 lab FTP 服务器端到端验证 FTP/FTPS 下载并逐字节校验文件 |
| [`header_text.rs`](./header_text.rs.md) | 验证含非 ASCII 字符的头值在自有连接与浏览器式连接上逐字节送达 |
| [`hub.rs`](./hub.rs.md) | 测试 hub 包列举与下载：HF 仓库、GitHub release/tag 经 labserver 假 API |
| [`itch.rs`](./itch.rs.md) | 测试 itch.io 下载流程：假站点、按钮取址、地址 403 与页面来源 |
| [`lulustream.rs`](./lulustream.rs.md) | 测试 LuluStream 链接下载：假站点、质量表单与过期链接 |
| [`mediafire.rs`](./mediafire.rs.md) | 用 lab 假 MediaFire 测试 MediaFire 链接下载 |
| [`memory.rs`](./memory.rs.md) | 验证下载在磁盘落后时占用的内存有上界 |
| [`mirrors.rs`](./mirrors.rs.md) | ! A download's mirrors (#1693): parts of the file come from other addresses of the same file, ! each used only once it proved to be that file, none of the downl… |
| [`new_address.rs`](./new_address.rs.md) | ! A download that goes on from a new address (Refresh download address, a link the browser hands ! over, a redirect that leads elsewhere now) first makes sure t… |
| [`no_answer.rs`](./no_answer.rs.md) | 验证服务器无响应直接断开时改用自有 UA 重试一次 |
| [`own_name.rs`](./own_name.rs.md) | 验证浏览器 UA 被拒后改用自有 UA 重试并记住站点 |
| [`post.rs`](./post.rs.md) | 端到端测试 Options::post 表单下载与文件钩子 |
| [`rapidgator.rs`](./rapidgator.rs.md) | 测试 Rapidgator 链接下载对接 lab 的假站 |
| [`remotezip.rs`](./remotezip.rs.md) | 用实验室服务器的假 ZIP 测试远程 ZIP 的列举与单文件抓取 |
| [`rule_headers.rs`](./rule_headers.rs.md) | 验证站点规则头会附加到匹配地址的每个下载请求 |
| [`server.rs`](./server.rs.md) | 测试下载与探测视图如何报告其服务器地址与往返时延 |
| [`short_body.rs`](./short_body.rs.md) | 测试被截断的响应不会被当作已完成文件 |
| [`socks.rs`](./socks.rs.md) | 测试经 SOCKS5/4 代理下载 HTTP 与 FTP 内容 |
| [`unlock.rs`](./unlock.rs.md) | 端到端测试经服务账号解锁下载的完整流程 |
| [`web_page.rs`](./web_page.rs.md) | 测试网页内容被当作文件时报错而非保存 |
| [`wetransfer.rs`](./wetransfer.rs.md) | 测试 WeTransfer 链接经实验室假服务下载 |

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
