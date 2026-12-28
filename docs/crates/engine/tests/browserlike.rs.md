# `crates/engine/tests/browserlike.rs`

> 所属目录：[`crates/engine/tests/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 测试被 bot 检查拒绝后改用浏览器式连接重试下载

## 关键符号

- （测试文件，无导出符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 整个文件由 feature "browser-connection" 门控
- 依赖 mdm_labserver 的 browser_only 故障模拟挑战
- 重试仅一次，后续请求只走该浏览器式连接

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
