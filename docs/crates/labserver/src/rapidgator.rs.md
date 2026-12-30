# `crates/labserver/src/rapidgator.rs`

> 所属目录：[`crates/labserver/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 模拟 Rapidgator 的文件页与限时下载链接供引擎测试

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 主机名靠 Host 头区分（SITE/FILES/FILES2/HOSTS），测试需把主机解析到本服务
- 链接自首次请求起计时（lasting_link），到期后返回 404
- 缺少 COOKIE 时页面不含下载链接；id 编码大小、时长、请求次数与是否重定向

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
