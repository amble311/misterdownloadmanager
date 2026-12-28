# `crates/labserver/assets/stream.js`

> 所属目录：[`crates/labserver/assets/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 模拟播放器拉取流清单、播放列表与分片以产生网络流量

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 只发请求不解码，<video> 挂 MediaSource 的 blob 地址
- 播放器元素与清单来自 data-player / data-manifest 属性
- 全部播放器完成后把 <body data-stream> 置为 done 或 error

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
