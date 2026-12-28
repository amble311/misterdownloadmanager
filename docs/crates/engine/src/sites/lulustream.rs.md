# `crates/engine/src/sites/lulustream.rs`

> 所属目录：[`crates/engine/src/sites/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 改写 LuluStream 观看链接并经页面表单取文件地址

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- lulustream.com / luluvdo.com / lplaygo.com 互为镜像，域名都要认
- 站点约每三次 POST 回一次表单（Security error），需按退避延时重投
- 签名链接会过期，浏览器给的链接须以对应质量页为 origin

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
