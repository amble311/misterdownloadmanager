# `crates/labserver/src/debrid_torrents.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 模拟 debrid 服务的种子添加、轮询与文件链接接口

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- info hash 前缀决定行为：dead 失败、one 只含 video.mkv、bad 路径越界
- 文件链接按服务不同：Real-Debrid/AllDebrid 用假主机，Premiumize 用直链
- 存储为进程级，但各 lab 只列出自己提交的传输，避免并行测试互相干扰

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
