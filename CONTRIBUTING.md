# 参与贡献

感谢你对 lockkeyrust 的兴趣！欢迎通过 Issue 和 Pull Request 参与改进。

## 报告问题

提交 Issue 时请尽量包含：

- Windows 版本（如 Windows 11 23H2）；
- 笔记本品牌与型号；
- 内置键盘的实例 ID / 硬件 ID（可运行 `lockkeyrust debug` 获取）；
- 实际现象与预期行为，以及托盘/命令行输出的关键信息。

## 开发与测试

1. 安装 Rust 工具链，并添加 GNU 目标：

   ```bash
   rustup target add x86_64-pc-windows-gnu
   ```

2. 构建：

   ```bash
   cargo build --release --target x86_64-pc-windows-gnu
   ```

3. 在**真实 Windows 设备**上验证锁定 / 解锁闭环，并确保 `cargo build` 无警告。

## 代码约定

- 以中文注释说明关键逻辑与 Win32 调用含义；
- 不引入重量级依赖，尽量只使用 Win32 API；
- 设备操作必须做真实结果校验，禁止"假成功"；
- 涉及设备移除 / 禁用的改动，请在真实设备上验证后再提交。

## 提交 Pull Request

- 一个 PR 聚焦一件事，说明改动原因与验证方式；
- 如改变了行为或配置字段，请同步更新 README。
