# `crates/engine/tests/no_answer.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 验证服务器无响应直接断开时改用自有 UA 重试一次

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 依赖 labserver 的 drop_browsers 故障模拟该服务器行为
- 仅在浏览器 UA 下被断开后才改用 own_agent；普通断网不应改变行为
- retry_delay 设为 50ms，改动重试参数会拖慢测试

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
