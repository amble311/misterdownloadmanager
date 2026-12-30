# `crates/engine/tests/unlock.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 端到端测试经服务账号解锁下载的完整流程

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 用假 Unlocker 模拟 debrid 服务，Answer 决定直链/拒绝/故障
- hoster.test 故意不可解析，下载成功即证明走了解锁器的直链
- Fake 的应答存于 Mutex<Option<Answer>>，调用次数用 AtomicU32 计数

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
