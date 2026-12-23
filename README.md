# Material UI

English · [简体中文](https://github.com/maui-rs/material_ui/blob/main/README-ZH.md)

Material 3 Expressive components for [MAUI](https://github.com/maui-rs/maui). Build adaptive layouts in Rust, generate light and dark themes from a seed color, and use the same controls with a pointer, keyboard or screen reader.

## Getting started

Requires Rust 1.97+ and MAUI 0.9.6+.

```sh
cargo add material_ui
```

## Gallery

Run the event editor from the Material UI repository root.

```sh
cd example
maui run
```

## Tests

Run the tests from the repository root.

```sh
cargo test
cargo test --manifest-path example/Cargo.toml --lib -- --ignored
node --test tests/host/wechat.cjs
```

Set `MAUI_GALLERY_OUTPUT` to save the gallery screenshots. The WeChat Mini Program test requires Node.js and MAUI CLI 0.9.6+.
