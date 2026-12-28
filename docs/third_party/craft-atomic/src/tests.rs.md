# `third_party/craft-atomic/src/tests.rs`

> 所属目录：[`third_party/craft-atomic/src/`](./INDEX.md)
> 这是骨架页：改动这个文件时，请同步更新下面的「职责 / 关键符号 / 注意事项」，不要让说明停留在旧版本。

## 职责

- 为原子保存引擎编写故障注入与临时目录测试

## 关键符号

- （未提取到导出 / 定义符号）

## 相关测试

- （未找到直接对应的测试文件）

## 修改时注意

- TempDir 用 pid+计数器命名，Drop 时先放开权限再删除目录
- 断言目录内不得残留 .craft_tmp 临时文件
- wasm32 下 pid 固定为 0，Unix 分支才设置 0o755 权限

## 人工补充

> 重新运行 `xzh init` / `/init` 时，本段（`xzh:manual` 标记之间）原样保留，可在此手写设计说明。

<!-- xzh:manual:start -->
<!-- xzh:manual:end -->
