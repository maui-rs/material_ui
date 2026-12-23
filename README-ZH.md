# Material UI

[English](https://github.com/maui-rs/material_ui) · 简体中文

Material UI 是 [MAUI](https://github.com/maui-rs/maui) 的 Material 3 Expressive 组件库。用 Rust 构建自适应布局，从一个种子色生成浅色和深色主题。组件支持鼠标、键盘和屏幕阅读器。

## 快速开始

需要 Rust 1.97+ 和 MAUI 0.9.6+。在 MAUI 项目目录下运行以下命令。

```sh
cargo add material_ui
```

## 组件示例

在 Material UI 仓库根目录运行以下命令。

```sh
cd example
maui run
```

## 测试

在组件库根目录运行以下命令。

```sh
cargo test
cargo test --manifest-path example/Cargo.toml --lib -- --ignored
node --test tests/host/wechat.cjs
```

设置环境变量 `MAUI_GALLERY_OUTPUT` 可保存示例截图。微信小程序测试需要 Node.js 和 MAUI CLI 0.9.6+。
