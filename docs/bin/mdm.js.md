# `bin/mdm.js`

> 所属目录：[`bin/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 按平台定位并启动原生 mdm 可执行文件的 Node 启动脚本

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 候选顺序：$MDM_BINARY、bin/native/<platform>-<arch>、target/release、target/debug
- win32 下可执行名为 mdm.exe，其余为 mdm
- 仅在存在 Cargo.toml 且 cargo --version 成功时才触发首次 cargo 构建

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
