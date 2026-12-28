# `crates/labserver/assets/feed.js`

> 所属目录：[`crates/labserver/assets/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 为 feed 页面的 video 建 MediaSource 并按播放器方式拉取内容

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 依赖 data-secs/data-file/data-preload/data-hls 属性驱动，改属性名需同步页面
- body[data-feed] 置为 done 或 error，失败原因写在 data-feed-error
- 只做取数与解码模拟，不真正解码；播放器间隔 3 秒依次启动

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
