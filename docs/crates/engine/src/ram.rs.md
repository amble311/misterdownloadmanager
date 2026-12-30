# `crates/engine/src/ram.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 查询系统当前可用内存字节数，供下载方按平台取值

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- available() 过滤掉 0，系统说不出来时返回 None，调用方需自行保留上限
- 各平台口径不同：Windows 可用物理内存、Linux MemAvailable、macOS 空闲百分比×总内存
- unsafe FFI 调用：MEMORYSTATUSEX 需先置 dwLength 为结构体大小

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
