# `crates/engine/src/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 46 个文件（2 个子目录）：决定 MDM 对外发送的 User-Agent 取值；校验分片规划器分配结果的不变量与顺序模式行为；识别 archive.org 主机并判定重定向两端是否同一 par… 等

## 子目录

| 子目录 | 文件数（含子目录） | 职责 | 明细 |
| --- | --- | --- | --- |
| `planner/` | 1 | 共 1 个文件：校验分片规划器分配结果的不变量与顺序模式行为 | [`INDEX.md`](./planner/INDEX.md) |
| `sites/` | 10 | 共 10 个文件：识别 archive.org 主机并判定重定向两端是否同一 par…；解析 Google Drive/Docs 链接与页面文本，推导下载…；识别 gofile.… | [`INDEX.md`](./sites/INDEX.md) |

## 文件

| 文件 | 说明 |
| --- | --- |
| [`agent.rs`](./agent.rs.md) | 决定 MDM 对外发送的 User-Agent 取值 |
| [`browserlike.rs`](./browserlike.rs.md) | 提供浏览器指纹式连接，供站点拒绝 MDM 自身连接时重试下载 |
| [`coding.rs`](./coding.rs.md) | 按 Content-Encoding 解码下载内容并落盘为文件本体 |
| [`cookies.rs`](./cookies.rs.md) | 维护单次下载专用的 Cookie 罐并按浏览器规则发送 |
| [`disk.rs`](./disk.rs.md) | 下载前检查目标卷的可用空间与文件系统 |
| [`dns.rs`](./dns.rs.md) | ! Name resolution for downloads: a dead address must not stall every new connection. ! ! hyper tries a host's addresses of one family one after another, each wi… |
| [`docs.rs`](./docs.rs.md) | ! Folders reached through a document provider instead of by path (#3243). On Android 11 and ! later a folder picked on a removable drive (an SD card, a USB driv… |
| [`download.rs`](./download.rs.md) | 执行单次下载：探测、并行分段、按位置写入与进度上报 |
| [`fault.rs`](./fault.rs.md) | 把网络失败归类为可被人理解与处理的故障类型 |
| [`folder.rs`](./folder.rs.md) | 读取 FTP 目录与网页目录列表并递归收集子目录文件 |
| [`ftp.rs`](./ftp.rs.md) | 实现 FTP/FTPS 下载：多连接分段取回、控制会话复用与代理支持 |
| [`headertext.rs`](./headertext.rs.md) | 把外部来源文本转为 HTTP 头值，保留 UTF-8 字节并拒绝控制字符 |
| [`hosts.rs`](./hosts.rs.md) | 按主机学习连接数上限，避免被拒绝的额外连接耗尽重试 |
| [`html.rs`](./html.rs.md) | 提供引擎所需的最小 HTML 读取：标签、属性、链接与视频声明 |
| [`hub.rs`](./hub.rs.md) | 列举 HF 仓库、GitHub release 与共享 Drive 文件夹为待下载包 |
| [`kept.rs`](./kept.rs.md) | 挑选磁盘上已有字节与新地址副本比对的范围 |
| [`lib.rs`](./lib.rs.md) | 声明引擎各模块并对外重导出公共 API |
| [`limiter.rs`](./limiter.rs.md) | 实现单下载共享的令牌桶限速器 |
| [`mirrors.rs`](./mirrors.rs.md) | ! A download's other addresses for the same file (#1693, the per-download part of #2066): ! parts of the file are fetched from them beside the download's own ad… |
| [`naming.rs`](./naming.rs.md) | ! Choosing the local file name for a download. |
| [`net.rs`](./net.rs.md) | ! Options → Proxy / Socks → Network adapter (#35): every connection MDM opens goes out through ! the chosen adapter (a VPN's, usually), or not at all. ! ! A soc… |
| [`pac.rs`](./pac.rs.md) | ! Proxy auto-config (Options → Proxy / Socks → "Use automatic configuration script"): the ! script's `FindProxyForURL(url, host)` decides the proxy for each add… |
| [`planner.rs`](./planner.rs.md) | ! Dynamic segmentation planner — pure logic, no I/O. ! ! Implements IDM's documented rule (notes/ENGINE.md §1). When a connection is free it: ! 1. takes an unas… |
| [`ram.rs`](./ram.rs.md) | ! The computer's free memory, as its system counts it for a program that wants more: what a ! download may keep in memory for a disk that is behind (`download::… |
| [`remotezip.rs`](./remotezip.rs.md) | ! Files out of a ZIP on a server (#1775). A ZIP keeps its table of contents (the central ! directory) at its end, so on a server that sends parts of a file (`Ra… |
| [`repair.rs`](./repair.rs.md) | ! Downloading again the damaged parts of a finished file (#1661): an archive test found entries ! whose bytes don't read back, and the format said where they ar… |
| [`ruleheaders.rs`](./ruleheaders.rs.md) | ! The headers a site rule adds to a download's requests (Options → Connection → Site rules, ! #1778): asked for each address as a request goes there, a redirect… |
| [`server.rs`](./server.rs.md) | ! Where a download's server is, as the download sees it (#140): the address that answered, how ! long its own connections took to open (no extra probe: every co… |
| [`slowdisk.rs`](./slowdisk.rs.md) | ! A disk slower than the network, for tests and measurements (#361, #782): with ! `Options::slow_disk`, the part file's writes and flushes go through it. It beh… |
| [`sparse.rs`](./sparse.rs.md) | ! Sparse part files (D-008 amendment, 2026-10-29). ! ! Extending a file with `set_len` and then writing far into it makes NTFS zero-fill everything ! before the… |
| [`state.rs`](./state.rs.md) | ! Resume state: `<file>.mdm.json` beside the part file (notes/ENGINE.md §3). ! ! Request headers (cookies, authorization) are deliberately not stored: whoever r… |
| [`tls.rs`](./tls.rs.md) | ! The certificates secure connections (HTTPS, FTPS, DNS over TLS or HTTPS) check servers with: ! the system's, and Mozilla's ([`mozilla_roots`], the ones Firefo… |
| [`unlock.rs`](./unlock.rs.md) | ! Downloads through a service account (#44, debrid services such as Real-Debrid): a file host's ! link is turned, through the service's API and the user's own a… |
| [`verify.rs`](./verify.rs.md) | ! Whole-file checksums (beyond IDM, D-015): verify a finished download when its hash is known — ! given by the user, published by the file's site, or announced… |
| [`wanted.rs`](./wanted.rs.md) | ! How many connections a running download keeps open (#2687): the number it started with, and ! the one the user picks while it runs ([`crate::download::Downloa… |

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
