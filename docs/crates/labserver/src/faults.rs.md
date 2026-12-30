# `crates/labserver/src/faults.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 定义并解析故障注入配置（限速、并发、断连）

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- deny_unknown_fields + serde(default)，新增字段要兼容旧串
- 字节数走 size_opt 反序列化，支持 1M 之类写法
- rate 限单个响应，link_rate 为所有连接共享，burst 仅在限速下有意义

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
