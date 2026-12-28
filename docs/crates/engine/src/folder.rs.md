# `crates/engine/src/folder.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 读取 FTP 目录与网页目录列表并递归收集子目录文件

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 防御式解析：../、指向别站、带 query、非普通名、控制字符都不是条目
- 上限 MAX_DEPTH=10、MAX_FILES=10000、MAX_FOLDERS=500、单次列表 LISTING_MAX 字节
- 不跟随 FTP 符号链接；子目录列表来自另一地址（重定向）时跳过

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
