# `crates/engine/src/tls.rs`

> 所属目录：[`crates/engine/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 组装 TLS 信任根：系统证书加 Mozilla 证书

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 系统无证书时仍返回客户端，安全连接以 NO_ROOTS 失败并映射为 Error::NoCertificates
- NO_ROOTS 文案供命令行与事件日志使用，各接口自行措辞
- provider() 为 crate 内共享的 aws_lc_rs 提供者，torrent 会话同样使用

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
