# `crates/engine/examples/slow_disk.rs`

> 所属目录：[`crates/engine/examples/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 演示慢磁盘下载场景并统计速度、停顿与连接回收

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- 参数为 url、folder，可选 disk rate 与 cache；缺省时写真实磁盘
- size() 只接受 K/M/G 后缀，未知单位会 panic
- 结束时删除生成的文件，需配合 mdm-labserver 提供大文件

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
