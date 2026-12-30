# `crates/labserver/src/tree.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 构造测试用的假目录树并按 HTTP/FTP 风格列出条目

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- HUGE=25000 个文件，超过普通读取器的列举上限
- hostile 树只真实含 ok.bin 与 sub/inner.bin，其余是 ../、绝对路径、链接等陷阱
- tree 含带空格的目录与文件名，样式分 apache/nginx/iis 与 MLSD/LIST

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
