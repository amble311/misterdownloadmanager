# `crates/engine/tests/rapidgator.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试 Rapidgator 链接下载对接 lab 的假站

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 通过 Options::hosts 把 Rapidgator 主机指向 127.0.0.1
- Referer 仅为站点地址，Cookie 为 premium 会话，勿随意改
- 过期链接返回 404，依赖 lab 的 rapidgator 模块行为

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
