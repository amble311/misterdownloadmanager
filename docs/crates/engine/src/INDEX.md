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
| [`dns.rs`](./dns.rs.md) | 为下载解析域名：按配置选 DNS 并竞态连接多地址 |
| [`docs.rs`](./docs.rs.md) | 经文档提供者读写下载文件，未覆盖路径回退文件系统 |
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
| [`naming.rs`](./naming.rs.md) | 根据服务器响应与 URL 推导下载文件的本地名称 |
| [`net.rs`](./net.rs.md) | 按选项选择代理/网络适配器并绑定套接字实现 kill switch |
| [`pac.rs`](./pac.rs.md) | 在 QuickJS 沙箱中执行 PAC 脚本并给出代理路由 |
| [`planner.rs`](./planner.rs.md) | 实现动态分段规划：抢占、切分与初始均分 |
| [`ram.rs`](./ram.rs.md) | 查询系统当前可用内存字节数，供下载方按平台取值 |
| [`remotezip.rs`](./remotezip.rs.md) | 通过 Range 请求列举并抓取远端 ZIP 中的单个文件 |
| [`repair.rs`](./repair.rs.md) | 把已下载文件的损坏区间重建为续传状态以重新抓取 |
| [`ruleheaders.rs`](./ruleheaders.rs.md) | 按地址计算站点规则为下载请求追加的请求头 |
| [`server.rs`](./server.rs.md) | 记录下载所见服务器地址、连接耗时、代理与 CDN |
| [`slowdisk.rs`](./slowdisk.rs.md) | 模拟慢磁盘以限速分片文件的写入与刷盘 |
| [`sparse.rs`](./sparse.rs.md) | 将大文件标记为稀疏以避免 NTFS 零填充 |
| [`state.rs`](./state.rs.md) | 读写下载续传状态文件 <file>.mdm.json |
| [`tls.rs`](./tls.rs.md) | 组装 TLS 信任根：系统证书加 Mozilla 证书 |
| [`unlock.rs`](./unlock.rs.md) | 定义 Unlocker 抽象以经服务账号换取直链 |
| [`verify.rs`](./verify.rs.md) | 按已知哈希校验下载完成文件的完整性 |
| [`wanted.rs`](./wanted.rs.md) | 跟踪下载的目标连接数与当前已开启的连接 |

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
