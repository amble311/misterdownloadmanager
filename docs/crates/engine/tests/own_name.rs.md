# `crates/engine/tests/own_name.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 验证浏览器 UA 被拒后改用自有 UA 重试并记住站点

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 依赖 labserver 的 refuse_browsers 故障（拒绝含 Mozilla/ 的 UA）
- 重试须沿用相同的 cookie、Referer 与 range 请求头
- 站点按会话记住，续传也应继续使用自有 UA

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
