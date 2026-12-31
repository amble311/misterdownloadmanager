（必须执行）本文档只设计与记录重要说明、详细设计文档位置的映射、总体框架等
（必须执行）改动代码时同步更新此设计文档与文档中对应的docs下的明细设计文档；
（必须执行）修改 / 新增 / 删除 / 重命名项目文件时，必须同步更新 `docs/` 下与它一一对应的骨架页（`docs/<原路径>.md`）以及该文件所在目录的 `INDEX.md`，不允许让镜像文档静默过期；

# mdm-terminal 开发规范

## 项目概览

- 项目：`mdm-terminal`（v0.8.0）
- 简介：Mister Download Manager — a terminal-only, command-driven download tool (segmented, resumable downloads with a persistent list)
- 技术栈：Node.js、Rust
- 包管理器：npm
- 测试：cargo test
- 规模：160 个文件、28 个目录，另有 1 个虚拟环境 / 依赖目录（仅目录级说明）

## 常用命令

- 安装依赖：`npm install`
- 构建：`npm run build`
- 测试：`cargo test`

## 整体架构

| 目录 | 文件数 | 职责 | 明细 |
| --- | --- | --- | --- |
| `bin/` | 2 | 共 2 个文件（1 个子目录）：按平台定位并启动原生 mdm 可执行文件的 Node 启动脚本 等 | [`docs/bin/INDEX.md`](./docs/bin/INDEX.md) |
| `crates/` | 138 | 共 138 个文件（3 个子目录）：演示慢磁盘下载场景并统计速度、停顿与连接回收；用引擎执行下载并解析代理、DNS 等网络选项；校验分片规划器分配结果的不变量与顺序模式行为 等 | [`docs/crates/INDEX.md`](./docs/crates/INDEX.md) |
| `fuzz/` | 4 | 共 4 个文件（1 个子目录） | [`docs/fuzz/INDEX.md`](./docs/fuzz/INDEX.md) |
| `scripts/` | 1 | 共 1 个文件：npm postinstall 确保原生 mdm 二进制可用 | [`docs/scripts/INDEX.md`](./docs/scripts/INDEX.md) |
| `third_party/` | 5 | 共 5 个文件（1 个子目录）：提供崩溃安全的原子文件替换写入引擎；为原子保存引擎编写故障注入与临时目录测试；Vendored from storytold/craft-lib…… | [`docs/third_party/INDEX.md`](./docs/third_party/INDEX.md) |

- 虚拟环境 / 依赖目录（仅目录级说明，不逐文件镜像）：`target/`（构建 / 缓存产物目录（target）：自动生成，不逐文件镜像）；明细见对应目录的 `INDEX.md`。

- 修改某个目录前，先打开上表对应的 `INDEX.md`，再进入具体文件的镜像页；
- 目录依赖与模块边界以各页面事实为准。

## 文档地图

- 总索引 `docs/INDEX.md`；目录索引 `docs/<目录>/INDEX.md`（如 `docs/bin/INDEX.md`）；文件页 `docs/<原路径>.md`（如 `docs/bin/native/linux-x64/mdm.md`）；
- 不镜像：`docs/` 自身、`AGENTS.md`（本文件）、隐藏目录（`.git`、`.officecli` 等）；虚拟环境 / 依赖 / 构建目录（`venv`、`node_modules`、`dist` 等）不逐文件镜像，仅在所在目录的 INDEX 中给目录级说明。

## 开发约定

- 修改后运行上面的测试 / 构建命令；无法验证时说明原因与风险。
- 本文件与 `docs/` 的说明按「事实」维护：写文件路径、符号名、命令、数据文件，不写「大概 / 应该」或推测。
- 页面缺失、条目对不上或说明已过期时，重新生成文档骨架并同步更新。
- 文档改动涉及设计 / 目录 / 命令 / 约定的变化时，**必须在最终回复里额外告知用户**，不要只提交文件改动。

## 错误与诊断记录（bug 追踪）

- 本节约定**本项目**（当前目录所在项目）自身的错误与诊断记录方式，是开发本项目时必须遵守的约定。
- 理念：每个 bug 都要留下**可复现的现场** —— 连续的事件时间线 + 结构化错误报告 + 业务日志；失败路径必须落盘，不能只抛一句报错或静默吞掉（catch 后至少记一条诊断事件）。
- 错误报告：同类错误按签名去重并累加 `count`，带版本 / 运行环境 / 工作目录 / 堆栈 / 最近上下文与出错前的诊断事件面包屑；写入前脱敏（密钥 / Token / 密码），有数量上限。
- 诊断事件：JSONL 事件流（关键操作、外部调用与失败、重试 / 回退、中止、崩溃、后台错误），永不抛错、有大小上限滚动，内存保留最近一段供错误报告附带。
- 落地要求：为本项目建立或接入统一的诊断事件流与错误报告（例如项目日志目录下的 `diag.jsonl` 与 `errors/`，或复用项目已有的日志 / 上报体系）；新增或修改功能时把新的失败路径接入；排查 bug 先看这些记录；修复后说明根因、改动与验证方式。

## 版本管理

- 当前版本：`0.8.0`（版本号记录在本节；若项目已有 `package.json` / `pyproject.toml` / `VERSION` 等版本字段，需同步更新为同一版本号）。
- 每次修改代码 / 功能后，根据改动大小**自动递增**版本号并同步本行（以及项目已有的版本字段）：
  - 补丁 `+0.0.1`：bug 修复、文案 / 配置小调整等无行为变化的小改动；
  - 次版本 `+0.1.0`：新增功能、向后兼容的行为变化、较大重构；
  - 主版本 `+1.0.0`：不兼容变更、重大架构调整或里程碑发布。
- 版本号变化时在变更记录（项目根 `CHANGELOG.md`，无则新建或沿用项目已有变更记录）追加本次改动摘要，并在最终回复里告知用户新版本号。

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
## 错误与诊断记录实现（v0.7.0）

- 诊断事件流：`crates/mdm/src/diag.rs` 写入数据目录 `diag.jsonl`（2 MiB 滚动到 `diag.jsonl.1`，内存保留最近 32 条作面包屑），记录 command.start/command.finish、download.start/download.done、download.paused、download.resume、download.restart（回退）、download.checksum-mismatch/size-unchecked（回退）、config.saved、pause.requested、command.failed、download.failed、cli.rejected、panic（crash）等事件；写入前统一脱敏。
- 错误报告：`crates/mdm/src/errors.rs` 写入数据目录 `errors/`，按签名去重累加 `count`，附带版本/OS/架构/工作目录、context、backtrace 与出错前诊断事件面包屑，脱敏后写入，最多保留 100 份；`mdm errors` 读取/清空（清空同时清理 `diag.jsonl`）。
- 接入点：`crates/mdm/src/main.rs`（CLI 解析失败、命令执行失败/成功、panic hook、pause、config、remove --delete）与 `crates/mdm/src/download.rs`（下载开始/完成/失败/暂停/恢复）。
- 明细设计见 `docs/crates/mdm/src/diag.rs.md`、`docs/crates/mdm/src/errors.rs.md`、`docs/crates/mdm/src/main.rs.md`、`docs/crates/mdm/src/download.rs.md`。
### v0.8.0 补充

- 裸 URL 自动补 `get`：`main::normalize_args` 在 `Cli::try_parse_from` 前把首个位置参数是受支持 URL 的命令改写为 `mdm get <URL>`（`--json` 等全局选项可在前）。
- 旧日志迁移：`errors::migrate_legacy` 在 `main` 启动时把 `errors.log.1` / `errors.log` 中的记录按报告格式写入 `errors/` 后删除旧文件（写入失败则保留旧文件）。
- 面包屑顺序：错误报告先于本次错误诊断事件写入，`breadcrumbs` 只包含出错前的事件（`main`、`download.rs`、`install_panic_hook` 均已调整）。
- 暂停结果：`download::was_paused()` 标记本次进程是否暂停过下载，`command.finish` 的 `outcome` 为 `paused` 而非 `ok`。
- 自动清理：`main::cleanup_expired_paused` 在每个命令执行前运行；`status == paused` 且 `updated_at.max(created_at)` 距今超过 7 天（`PAUSED_RETENTION_SECS`）的记录及其 part/dest/state 文件被删除，记录 `cleanup.expired` 事件；清理异常记录 `cleanup.failed` 警告且不影响命令本身。
<!-- manual:end -->
