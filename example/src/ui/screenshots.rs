use super::{Gallery, MotionScheme, Shape, Theme, pick_cover};
use maui::{AppContext, HeadlessAppContext, px, size};
use std::sync::Arc;

#[test]
#[ignore = "requires a headless renderer"]
fn render_gallery() {
    let output = std::env::var_os("MAUI_GALLERY_OUTPUT").map(std::path::PathBuf::from);
    let mut cx = HeadlessAppContext::with_platform(
        maui_platform::current_text_system(),
        Arc::new(()),
        maui_platform::current_headless_renderer,
    );
    for (name, tab, width) in [
        ("details", 0, 720.),
        ("calendar", 1, 390.),
        ("dialog", 0, 390.),
        ("expressive", 2, 390.),
        ("expressive_wide", 2, 720.),
        ("shapes", 2, 390.),
    ] {
        let dark = matches!(name, "dialog" | "expressive_wide");
        cx.update(|cx| {
            let mut theme = if dark { Theme::dark() } else { Theme::light() };
            theme.motion = MotionScheme::disabled();
            theme.install(cx)
        });
        let window = cx
            .open_window(size(px(width), px(820.)), |_, cx| {
                cx.new(|_| Gallery {
                    tab,
                    confirm: name == "dialog",
                    ..Gallery::default()
                })
            })
            .unwrap();
        let handle = window.into();
        if name == "shapes" {
            cx.update_window(handle, |_, w, cx| {
                pick_cover(Shape::Cookie7Sided, w, cx).detach()
            })
            .unwrap();
        }
        for _ in 0..2 {
            cx.update_window(handle, |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
            cx.run_until_parked();
        }
        let img = cx.capture_screenshot(handle).unwrap();
        let dimensions = img.size();
        let bytes = img.into_bytes();
        let (pixels, remainder) = bytes.as_chunks::<4>();
        assert!(remainder.is_empty());
        assert!(pixels.iter().any(|pixel| pixel != &pixels[0]));
        cx.update_window(handle, |_, w, cx| {
            w.refresh();
            w.draw(cx).clear(cx);
        })
        .unwrap();
        let repeated = cx.capture_screenshot(handle).unwrap().into_bytes();
        let changed = bytes
            .iter()
            .zip(&repeated)
            .filter(|(a, b)| a.abs_diff(**b) > 3)
            .count();
        assert!(
            changed <= bytes.len() / 1000,
            "{name}: unstable render ({changed} channels)"
        );
        if let Some(dir) = &output {
            std::fs::create_dir_all(dir).unwrap();
            let mut bytes = bytes;
            for pixel in bytes.as_chunks_mut::<4>().0 {
                pixel.swap(0, 2);
            }
            image::save_buffer(
                dir.join(format!("material_{name}.png")),
                &bytes,
                dimensions.width.into(),
                dimensions.height.into(),
                image::ColorType::Rgba8,
            )
            .unwrap();
        }
        cx.update_window(handle, |_, w, _| w.remove_window())
            .unwrap();
    }
}
