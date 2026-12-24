# Material UI

English · [简体中文](https://github.com/maui-rs/material_ui/blob/main/README-ZH.md)

Material 3 Expressive components for [MAUI](https://github.com/maui-rs/maui). Build adaptive layouts in Rust, generate light and dark themes from a seed color, and use the same controls with a pointer, keyboard or screen reader.

## Getting started

Run this command in your MAUI project directory.

```sh
maui add material_ui
```

## Gallery

Open the [interactive gallery](https://maui.rs/docs/examples) to explore components, color roles, typography and elevation. The
list button in the app bar jumps to any of the six component groups. Tap the
info button beside a sample to see which Rust types it uses. On wide screens
the two columns scroll independently.

Open **More components** in the Cards sample to try tables, sortable lists, menus and typed forms.

```sh
cd example
maui run
```

## Common interactions

| Goal | API |
| --- | --- |
| Validate without submitting | Call `FormState::validate_field` for one field or `FormState::validate` for the whole form. |
| Load suggestions | Use `Autocomplete::try_remote` for an input or `SearchAnchor::remote` for a search page. Both handle loading, errors and retries. |
| Customize an input | Wrap a control with `InputDecoration::wrap`. A remote autocomplete accepts separate `.editor(...)` and `.container(...)` builders. |
| Select text across paragraphs | Add nested text to `SelectionArea`. A long press selects a word. Drag to extend the selection. |
| Group drawer items | Use `.section(index, title)`, `.divider(index)` or `.before(index, child)`. Only destinations count toward the selected index. |
| Adapt a switch to the host | Use `Switch::adaptive` or `SwitchListTile::adaptive` for an Apple-style switch on iOS and macOS, including in a browser. |
| Keep an action available | A `Snackbar` with an action stays open by default. Set `.timeout(...)` to dismiss it automatically. |
| Share ink effects | Wrap `InkResponse` and `InkWell` in `Material::new(id)`. A response can spread to the surface edge. A well clips to its own shape. |
| Style a group of controls | Return a background and foreground from `WidgetStateProperty::resolve_with` and apply it with `.scope(child)`. |
| Open a search page | Use `SearchAnchor::full_screen(true)`. Selecting or submitting commits the query. Going back discards the draft. |
| Build cascading menus | Add a `SubmenuButton` to a `MenuAnchor`. On narrow screens the submenu opens in the current panel with a back action. |
| Collapse a header | Pass a `SliverAppBar` to `NestedScrollView`. Set `.floating(true)` to reveal it on reverse scroll and `.snap(true)` to finish the motion. |
| Size carousel items | `Carousel::weights([6, 3, 1])` allocates 60%, 30% and 10% of the visible width. |

## Motion

Use `PageTransition::new(id, key, cx, move |view, cx| ...)` to animate a change of page. Capture the page key in the closure so the outgoing page keeps its own content until the transition ends. Use `PageTransition::builder` for direct access to the window and application.

`TabController::select` animates across any number of tabs. `jump_to` changes pages immediately. If every tab is disabled, `active_index()` returns `None`.

`ScrollView` and `ListView` default to `ScrollbarVisibility::Auto`. Scrolling or moving the pointer to the edge shows the thumb. After 650 ms of inactivity it fades out over 220 ms. It stays visible during a drag. Use `.scrollbar(ScrollbarVisibility::Always)` to keep it visible, or choose `System` or `Hidden`. Set `ScrollbarTheme.hovered` and `ScrollbarTheme.dragged` to customize the colors and thickness for each state.

`BottomSheet::show`, `Drawer::show`, `Menu::show`, `Dialog::show`, `Snackbar::show` and `Navigator::push` handle entrance and exit automatically. Results arrive immediately on dismissal. The surface stays mounted until the exit finishes. Removing a component directly from the view tree ends its animation.

The default is `MotionScheme::expressive()`. Other presets include `standard()`, `fade()` and `disabled()`. Set `theme.motion` globally, use `motion.scope(child)` for a subtree or apply `.motion(motion)` to a component. System reduced motion always takes precedence.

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

Use `.icon_pairs(...)` on navigation bars and rails to cross-fade between each destination’s regular and selected glyphs. For icon buttons, use `.selected_icon(...)` with `.selected(value)`.

## Tests

Run the tests from the repository root.

```sh
cargo test
cargo test --manifest-path example/Cargo.toml --lib -- --include-ignored
node --test tests/host/wechat.cjs
```

Set `MAUI_GALLERY_OUTPUT` to save the gallery screenshots. The WeChat Mini Program test requires Node.js and MAUI CLI 0.9.6+.
