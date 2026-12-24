use super::{
    Date, DatePicker, Dialog, Gallery, MotionScheme, Screen, Theme, Time, TimePicker,
    TimePickerMode,
};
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
    for (name, screen, width) in [
        ("catalog", Screen::Components, 390.),
        ("navigation", Screen::Components, 390.),
        ("search", Screen::Components, 390.),
        ("desktop", Screen::Components, 1180.),
        ("phone", Screen::Components, 390.),
        ("compact", Screen::Components, 320.),
        ("tablet", Screen::Components, 760.),
        ("expanded", Screen::Components, 1520.),
        ("communication", Screen::Components, 390.),
        ("containment", Screen::Components, 390.),
        ("selection", Screen::Components, 390.),
        ("inputs", Screen::Components, 390.),
        ("calendar", Screen::Components, 390.),
        ("clock", Screen::Components, 360.),
        ("seed", Screen::Components, 390.),
        ("drawer", Screen::Components, 390.),
        ("sheet", Screen::Components, 390.),
        ("shapes", Screen::Components, 390.),
        ("colors", Screen::Color, 1180.),
        ("colors_phone", Screen::Color, 390.),
        ("type", Screen::Typography, 760.),
        ("type_phone", Screen::Typography, 390.),
        ("elevation", Screen::Elevation, 1180.),
        ("elevation_phone", Screen::Elevation, 390.),
    ] {
        let dark = matches!(
            name,
            "tablet" | "colors_phone" | "selection" | "elevation_phone"
        );
        cx.update(|cx| {
            let mut theme = if dark { Theme::dark() } else { Theme::light() };
            theme.motion = MotionScheme::disabled();
            theme.install(cx)
        });
        let window = cx
            .open_window(size(px(width), px(820.)), |_, cx| {
                cx.new(|_| Gallery {
                    screen,
                    ..Gallery::default()
                })
            })
            .unwrap();
        let handle = window.into();
        window
            .update(&mut cx, |view, w, cx| match name {
                "navigation" => view.columns[0].scroll_to_top_of_item(3),
                "search" => view.samples.color_search(cx).open(w, cx).detach(),
                "catalog" => super::catalog::open(&Default::default(), w, cx),
                "seed" => view.choose_seed(w, cx),
                "drawer" => view.open_drawer(&Default::default(), w, cx),
                "sheet" => super::components::show_sheet(&Default::default(), w, cx),
                "shapes" => super::components::show_shapes(&Default::default(), w, cx),
                "calendar" => Dialog::pick(
                    "Select date",
                    Date::new(2028, 2, 29).unwrap(),
                    w,
                    cx,
                    |d, change| DatePicker::new("calendar", d, change),
                )
                .detach(),
                "clock" => Dialog::pick(
                    "Select time",
                    Time::new(14, 30, 0, 0).unwrap(),
                    w,
                    cx,
                    |t, change| TimePicker::new("clock", t, change).mode(TimePickerMode::Dial),
                )
                .detach(),
                "communication" => view.columns[0].scroll_to_top_of_item(1),
                "containment" => view.columns[0].scroll_to_top_of_item(2),
                "selection" => view.columns[0].scroll_to_top_of_item(4),
                "inputs" => view.columns[0].scroll_to_top_of_item(5),
                _ => {}
            })
            .unwrap();
        for pass in 0..2 {
            cx.update_window(handle, |_, w, cx| {
                w.refresh();
                w.draw(cx).clear(cx);
            })
            .unwrap();
            cx.run_until_parked();
            if pass == 0 {
                // Capture the idle view after programmatic jumps to a section.
                cx.advance_clock(std::time::Duration::from_secs(1));
            }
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
        compare_golden(
            name,
            width as u32,
            u32::from(dimensions.width),
            u32::from(dimensions.height),
            &bytes,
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

// Compare spatial color averages on all renderers, with a finer check on
// the same font and GPU stack used to capture the reference.
fn compare_golden(name: &str, logical_width: u32, width: u32, height: u32, bytes: &[u8]) {
    use image::{
        RgbaImage,
        imageops::{FilterType, resize},
    };
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/goldens/macos")
        .join(format!("{name}.png"));
    let mut src = RgbaImage::from_raw(width, height, bytes.to_vec()).unwrap();
    for pixel in src.pixels_mut() {
        pixel.0.swap(0, 2)
    }
    let actual = resize(
        &src,
        logical_width.div_ceil(4),
        820_u32.div_ceil(4),
        FilterType::Triangle,
    );
    assert_eq!(
        width * 820,
        height * logical_width,
        "{name}: viewport aspect ratio"
    );
    if cfg!(target_os = "macos")
        && std::env::var_os("MAUI_UPDATE_GOLDENS").as_deref() == Some(std::ffi::OsStr::new("1"))
    {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        actual.save(&path).unwrap();
        return;
    }
    let expected = image::open(&path)
        .unwrap_or_else(|e| panic!("{}: {e}", path.display()))
        .into_rgba8();
    assert_eq!(
        actual.dimensions(),
        expected.dimensions(),
        "{name}: size changed"
    );
    let tiles = |img: &RgbaImage| resize(img, logical_width.div_ceil(36), 23, FilterType::Triangle);
    let a = tiles(&actual);
    let b = tiles(&expected);
    let mut off = 0;
    let mut total = 0u64;
    for (p, q) in a.pixels().zip(b.pixels()) {
        let delta = (0..3).map(|i| u64::from(p[i].abs_diff(q[i]))).sum::<u64>();
        off += usize::from(delta > 3 * 32);
        total += delta;
    }
    let cells = a.len() / 4;
    assert!(
        off * 10 <= cells && total <= cells as u64 * 3 * 10,
        "{name}: {off}/{cells} regions outside color tolerance"
    );
    if !cfg!(target_os = "macos") {
        return;
    }
    let mut changed = 0;
    let mut error = 0u64;
    for (a, b) in actual.iter().zip(expected.iter()) {
        let delta = a.abs_diff(*b);
        error += u64::from(delta);
        changed += usize::from(delta > 16);
    }
    assert!(
        changed * 100 <= actual.len() && error <= actual.len() as u64,
        "{name}: {changed} channels exceed tolerance, average difference {:.2}",
        error as f64 / actual.len() as f64
    );
}
