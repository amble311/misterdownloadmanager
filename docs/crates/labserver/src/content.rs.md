# `crates/labserver/src/content.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 按 (seed, offset) 确定性生成文件字节与媒体文件头

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 字节 i 是 (seed,i) 的纯函数，任意区间可无存储生成，改动算法会破坏已有校验
- media_head 仅支持 mp4/webm/mp3，其余返回 None
- MP4 头需与播放器读取的 ftyp/moov/mdat 结构一致

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
