# `crates/mdm/src/download.rs`

> 所属目录：[`crates/mdm/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 驱动引擎执行下载并解析代理等网络选项

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 代理密码只从 MDM_PROXY_PASSWORD 读取，命令行不接受密码
- Ending::Paused 表示用户暂停，调用方应停止本轮剩余 URL
- Ctx 决定进度输出位置与 JSON 输出模式

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
