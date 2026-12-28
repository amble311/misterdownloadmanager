# `crates/mdm/tests/cli.rs`

> 所属目录：[`crates/mdm/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 以真实 mdm 二进制对 labserver 跑端到端 CLI 测试

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- run() 设置 MDM_DATA_DIR 并清除 MDM_DOWNLOADS、MDM_PROXY_PASSWORD
- 记录断言依赖数据目录下的 downloads.json 结构
- 测试用 multi_thread 运行时，两个 worker 线程

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
