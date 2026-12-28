# `crates/labserver/src/mediafire.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 实现供引擎测试用的假 MediaFire 站点

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 靠 Host 头区分 www 与文件主机，测试需把 HOSTS 解析到本服务器
- key 形如 lab<SIZE>t<TTL ms>，不足 15 字符用 'z' 补齐
- 文件主机路径为 /t<过期ms>/<key>/<name>，过期后重定向到 repair 页

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
