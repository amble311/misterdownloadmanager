# `crates/engine/src/sites/wetransfer.rs`

> 所属目录：[`crates/engine/src/sites/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 解析 WeTransfer 链接并向其 API 取文件直链后下载

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- local-bartender 地址在浏览器外返回 404，不能直接下载
- direct_link 带签名会过期，链接本身是下载 origin 以便刷新
- 多文件传输由 /download 返回单个 ZIP；service worker 走的是 /waybill

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
