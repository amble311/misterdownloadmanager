# `crates/engine/src/ruleheaders.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 按地址计算站点规则为下载请求追加的请求头

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- Ruled::plain 列出可走明文 HTTP 的头名，勿随意加入
- 用户自选头（chosen）优先于规则同名头；规则中的 User-Agent 替换下载自带值
- kept_back 在 401/403 且缺少规则头时置位，secure 由 after_https 决定

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
