# `crates/engine/tests/server.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试下载与探测视图如何报告其服务器地址与往返时延

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 轮询 snapshot 直到 Done/Failed/Cancelled，断言 server.ip 为 127.0.0.1 且 rtt 非空
- opts() 固定 retry_delay 50ms、max_retries 1，改动重试语义会影响用例
- 依赖 LabServer 的 /gen 生成端点与 query 参数（seed、rate）

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
