# `crates/engine/src/headertext.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 把外部来源文本转为 HTTP 头值，保留 UTF-8 字节并拒绝控制字符

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 必须用 HeaderValue::from_bytes；from_str/try_from/parse 会拒绝非 ASCII
- 制表符允许，其它 ASCII 控制字符（含换行）一律拒绝
- 用于 cookie、Referer、User-Agent、站点规则与请求自带头等外部文本

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
