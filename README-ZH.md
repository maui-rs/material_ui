# Material UI

[English](https://github.com/maui-rs/material_ui) · 简体中文

Material UI 是 [MAUI](https://github.com/maui-rs/maui) 的 Material 3 Expressive 组件库。用 Rust 构建自适应布局，从一个种子色生成浅色和深色主题。组件支持鼠标、键盘和屏幕阅读器。

## 快速开始

在 MAUI 项目目录下运行以下命令：

```sh
maui add material_ui
```

## 组件示例

在卡片示例中点击 **More components** 可体验表格、列表排序、菜单和多类型表单。

Gallery 包含组件、配色、排版和层级四页。组件页分为六组，宽屏下左右两栏可独立滚动。点击顶栏的列表按钮可跳转到指定分组，点击示例标题旁的信息按钮可查看用到的 Rust 类型。配色页支持点击色块复制色值。

在 Material UI 仓库根目录运行以下命令。

```sh
cd example
maui run
```

## 常用交互

| 需求 | 用法 |
| --- | --- |
| 共用水波纹 | 用 `Material::new(id)` 包住 `InkResponse` 和 `InkWell`。前者可扩散到表面边界，后者限制在自身范围内。 |
| 统一状态色 | 用 `WidgetStateProperty::resolve_with` 返回背景色和前景色，再用 `.scope(child)` 应用于一组控件。 |
| 独立搜索页 | 给 `SearchAnchor` 设置 `.full_screen(true)`。选中或提交后更新查询，返回时丢弃草稿。 |
| 级联菜单 | 给 `MenuAnchor` 添加 `SubmenuButton`。空间不足时可在当前菜单内逐级进入和返回。 |
| 折叠标题栏 | 把 `SliverAppBar` 传给 `NestedScrollView`，用 `.floating(true)` 和 `.snap(true)` 控制反向展开和吸附。 |
| 自定义轮播 | `Carousel::weights([6, 3, 1])` 按 6∶3∶1 分配可见宽度。 |

## 动效

`ScrollView` 和 `ListView` 默认使用 `ScrollbarVisibility::Auto`。滚动或将指针移到边缘时显示滑块，静止 650 毫秒后用 220 毫秒淡出。拖动滑块期间保持可见。用 `.scrollbar(ScrollbarVisibility::Always)` 让滑块常显，也可选择 `System` 或 `Hidden`。

`BottomSheet::show`、`Drawer::show`、`Menu::show`、`Dialog::show`、`Snackbar::show` 和 `Navigator::push` 自动处理进退场。关闭时立即返回结果，退场结束后释放弹层。直接从视图树移除的组件无法继续播放退场动画。

默认使用 `MotionScheme::expressive()`。也可选择 `standard()`、`fade()` 或 `disabled()`。通过 `theme.motion` 统一设置，或用 `motion.scope(child)` 和组件的 `.motion(motion)` 局部调整。开启系统减少动态效果后，组件直接呈现最终状态。

```rust
use material_ui::{MotionScheme, SelectionTransition, SurfaceTransition};
use maui::SpringConfig;

let motion = MotionScheme {
    surface: SurfaceTransition::FadeSlide { distance: 0.35 },
    selection: SelectionTransition::Scale,
    spatial: SpringConfig::new(400., 36., 1.),
    ..MotionScheme::standard()
};
```

导航栏和导航轨的 `.icon_pairs(...)` 接收每项的普通和选中图标。图标按钮使用 `.selected_icon(...)` 和 `.selected(value)`。切换时组件会自动过渡。

## 测试

在组件库根目录运行以下命令。

```sh
cargo test
cargo test --manifest-path example/Cargo.toml --lib -- --include-ignored
node --test tests/host/wechat.cjs
```

设置环境变量 `MAUI_GALLERY_OUTPUT` 可保存示例截图。微信小程序测试需要 Node.js 和 MAUI CLI 0.9.6+。
