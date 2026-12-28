# `crates/engine/src/sites/gdrive.rs`

> 所属目录：[`crates/engine/src/sites/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 解析 Google Drive/Docs 链接与页面文本，推导下载地址

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 按页面结构（表单 id、隐藏输入、uc-error-* 类）匹配，不依赖文案
- Drive 三个主机用 Chrome 风格 UA，其他站点保持默认 agent
- 保留的提示信息长度上限 MESSAGE_MAX=300

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
