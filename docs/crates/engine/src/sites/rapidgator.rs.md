# `crates/engine/src/sites/rapidgator.rs`

> 所属目录：[`crates/engine/src/sites/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 解析 Rapidgator 文件页，提取并刷新其下载直链

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 纯函数，只处理地址与页面文本，由 download 经 sites 调用，勿在此发请求
- 直链靠形状（文件主机的 /download/… 地址）识别，不依赖页面文案
- 页面来源为 Options::page 或浏览器 Referer；无登录/等待页时返回空结果

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
