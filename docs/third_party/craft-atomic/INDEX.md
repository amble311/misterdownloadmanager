# `third_party/craft-atomic/` 目录说明

> 这份目录是**项目目录树的镜像摘要**：每个文件一页 `docs/<原路径>.md`，每个目录一份 `docs/<目录>/INDEX.md`，树结构与项目一致。
> 例外：`docs/` 自身（生成物）与根 `AGENTS.md`（入口骨架）不镜像。
> 项目里增删改文件后，请同步增删改这里的条目与对应页面。

> **目录职责**：共 5 个文件（1 个子目录）：Vendored from storytold/craft-lib…；提供崩溃安全的原子文件替换写入引擎；为原子保存引擎编写故障注入与临时目录测试 等

## 子目录

| 子目录 | 文件数（含子目录） | 职责 | 明细 |
| --- | --- | --- | --- |
| `src/` | 2 | 共 2 个文件：提供崩溃安全的原子文件替换写入引擎；为原子保存引擎编写故障注入与临时目录测试 | [`INDEX.md`](./src/INDEX.md) |

## 文件

| 文件 | 说明 |
| --- | --- |
| [`Cargo.toml`](./Cargo.toml.md) | Vendored from storytold/craft-libs at commit 3eb5b528b08211844bc5c95c5a4fd169894d52ff (crates/atomic), the one crate the download engine needs from that reposit… |
| [`LICENSE-APACHE`](./LICENSE-APACHE.md) | （待补充：该文件的职责） |
| [`LICENSE-MIT`](./LICENSE-MIT.md) | （待补充：该文件的职责） |

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
