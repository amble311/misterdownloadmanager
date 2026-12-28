# `crates/mdm/src/store.rs`

> 所属目录：[`crates/mdm/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 持久化终端下载列表到 downloads.json 并加锁写入

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 数据目录取 MDM_DATA_DIR，否则 dirs::data_dir()/mdm
- Record 的 to_dir、connections 等字段带 serde 默认值
- 保存的请求头不含 Cookie 一项

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
