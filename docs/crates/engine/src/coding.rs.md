# `crates/engine/src/coding.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 按 Content-Encoding 解码下载内容并落盘为文件本体

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 大小与 Range 按编码后字节计，解码只在命名前做一次
- 未知或文件自带压缩的编码保持原样，仅在日志说明
- deflate 需兼容 zlib 与裸 Deflate 两种流

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
