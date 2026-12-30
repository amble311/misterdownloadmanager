# `crates/engine/src/sites/mediafire.rs`

> 所属目录：[`crates/engine/src/sites/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 识别 MediaFire 页面并从文件页取回下载地址

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 只按结构匹配（按钮 id、地址形状），不依赖页面文案
- is_site 需拒绝 mediafire.com.example 之类相似主机
- 过期地址会跳到 download_repair.php，须回到文件页重取

## 人工补充

> 本段在重新生成文档骨架时原样保留（标记之间的内容），可在此手写设计说明。

<!-- manual:start -->
<!-- manual:end -->
