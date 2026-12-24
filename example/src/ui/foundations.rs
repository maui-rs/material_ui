use super::*;
use maui::{ClipboardItem, Hsla};

fn page(id: &'static str, content: Div) -> Div {
    div().size_full().child(
        ScrollView::new(id).child(
            row()
                .w_full()
                .flex_none()
                .justify_center()
                .child(content.w_full().max_w(px(1120.)).p(px(16.)).pb(px(40.))),
        ),
    )
}

fn hex(color: Hsla) -> String {
    let c = color.to_rgb();
    let [r, g, b, a] = [c.r, c.g, c.b, c.a].map(|v| (v * 255.).round() as u8);
    let mut text = format!("#{r:02X}{g:02X}{b:02X}");
    if a != 255 {
        text.push_str(&format!("{a:02X}"));
    }
    text
}

fn swatch(t: Theme, name: &'static str, bg: Hsla, fg: Hsla) -> impl IntoElement {
    let value = hex(bg);
    let copy = value.clone();
    maui::ui::pressable(
        name,
        Role::Button,
        format!("Copy {name} {value}"),
        false,
        move |_, w, cx| {
            let write = cx.write_to_clipboard_async(ClipboardItem::new_string(copy.clone()));
            let text = copy.clone();
            w.spawn(cx, async move |cx| {
                let message = if write.await.is_ok() {
                    format!("Copied {text}")
                } else {
                    format!("Could not copy {text}")
                };
                let _ = cx.update(|w, cx| notice(message, w, cx));
            })
            .detach()
        },
    )
    .flex()
    .flex_col()
    .flex_1()
    .min_w_0()
    .min_h(px(76.))
    .p(px(10.))
    .rounded(px(t.corners.medium))
    .justify_between()
    .gap(px(8.))
    .bg(bg)
    .text_color(fg)
    .border_2()
    .border_color(maui::transparent_black())
    .focus_visible(move |s| s.border_color(fg))
    .hover(|s| s.cursor_pointer())
    .child(div().type_style(t.typography.label_large).child(name))
    .child(div().type_style(t.typography.body_small).child(value))
}

pub(super) fn colors(t: Theme, width: f32) -> Div {
    let c = t.colors;
    let roles = [
        ("Primary", c.primary, c.on_primary),
        ("On primary", c.on_primary, c.primary),
        (
            "Primary container",
            c.primary_container,
            c.on_primary_container,
        ),
        (
            "On primary container",
            c.on_primary_container,
            c.primary_container,
        ),
        ("Secondary", c.secondary, c.on_secondary),
        ("On secondary", c.on_secondary, c.secondary),
        (
            "Secondary container",
            c.secondary_container,
            c.on_secondary_container,
        ),
        (
            "On secondary container",
            c.on_secondary_container,
            c.secondary_container,
        ),
        ("Tertiary", c.tertiary, c.on_tertiary),
        ("On tertiary", c.on_tertiary, c.tertiary),
        (
            "Tertiary container",
            c.tertiary_container,
            c.on_tertiary_container,
        ),
        (
            "On tertiary container",
            c.on_tertiary_container,
            c.tertiary_container,
        ),
        ("Error", c.error, c.on_error),
        ("On error", c.on_error, c.error),
        ("Error container", c.error_container, c.on_error_container),
        (
            "On error container",
            c.on_error_container,
            c.error_container,
        ),
    ];
    let fixed = [
        ("Primary fixed", c.primary_fixed, c.on_primary_fixed),
        ("Primary fixed dim", c.primary_fixed_dim, c.on_primary_fixed),
        ("On primary fixed", c.on_primary_fixed, c.primary_fixed),
        (
            "On primary fixed variant",
            c.on_primary_fixed_variant,
            c.primary_fixed_dim,
        ),
        ("Secondary fixed", c.secondary_fixed, c.on_secondary_fixed),
        (
            "Secondary fixed dim",
            c.secondary_fixed_dim,
            c.on_secondary_fixed,
        ),
        (
            "On secondary fixed",
            c.on_secondary_fixed,
            c.secondary_fixed,
        ),
        (
            "On secondary fixed variant",
            c.on_secondary_fixed_variant,
            c.secondary_fixed_dim,
        ),
        ("Tertiary fixed", c.tertiary_fixed, c.on_tertiary_fixed),
        (
            "Tertiary fixed dim",
            c.tertiary_fixed_dim,
            c.on_tertiary_fixed,
        ),
        ("On tertiary fixed", c.on_tertiary_fixed, c.tertiary_fixed),
        (
            "On tertiary fixed variant",
            c.on_tertiary_fixed_variant,
            c.tertiary_fixed_dim,
        ),
    ];
    let surfaces = [
        ("Surface", c.surface, c.on_surface),
        ("Surface dim", c.surface_dim, c.on_surface),
        ("Surface bright", c.surface_bright, c.on_surface),
        ("Surface tint", c.surface_tint, c.on_primary),
        ("Container lowest", c.surface_container_lowest, c.on_surface),
        ("Container low", c.surface_container_low, c.on_surface),
        ("Container", c.surface_container, c.on_surface),
        ("Container high", c.surface_container_high, c.on_surface),
        (
            "Container highest",
            c.surface_container_highest,
            c.on_surface,
        ),
        ("On surface", c.on_surface, c.surface),
        ("On surface variant", c.on_surface_variant, c.surface),
        ("Outline variant", c.outline_variant, c.on_surface),
        ("Inverse surface", c.inverse_surface, c.inverse_on_surface),
        (
            "Inverse on surface",
            c.inverse_on_surface,
            c.inverse_surface,
        ),
        ("Inverse primary", c.inverse_primary, c.inverse_surface),
        (
            "Outline",
            c.outline,
            if c.surface.l > 0.5 {
                maui::white()
            } else {
                maui::black()
            },
        ),
        ("Shadow", c.shadow, maui::white()),
        ("Scrim", c.scrim, c.on_surface),
    ];
    let mut content = column().gap(px(24.));
    for (name, group) in [
        ("Color scheme", roles.as_slice()),
        ("Fixed colors", fixed.as_slice()),
        ("Surfaces", surfaces.as_slice()),
    ] {
        let rows = group
            .chunks(if width >= 740. { 4 } else { 2 })
            .map(|items| {
                div()
                    .flex()
                    .gap(px(6.))
                    .children(items.iter().map(|&(name, bg, fg)| swatch(t, name, bg, fg)))
            });
        content = content.child(
            column()
                .gap(px(12.))
                .child(heading(name, 2, t.typography.title_large))
                .child(column().gap(px(6.)).children(rows)),
        );
    }
    page("colors", content)
}

impl Gallery {
    pub(super) fn typography(&self, t: Theme, width: f32, cx: &Context<Self>) -> Div {
        let styles = if self.emphasized {
            t.emphasized
        } else {
            t.typography
        };
        let samples = [
            ("Display Large", styles.display_large),
            ("Display Medium", styles.display_medium),
            ("Display Small", styles.display_small),
            ("Headline Large", styles.headline_large),
            ("Headline Medium", styles.headline_medium),
            ("Headline Small", styles.headline_small),
            ("Title Large", styles.title_large),
            ("Title Medium", styles.title_medium),
            ("Title Small", styles.title_small),
            ("Body Large", styles.body_large),
            ("Body Medium", styles.body_medium),
            ("Body Small", styles.body_small),
            ("Label Large", styles.label_large),
            ("Label Medium", styles.label_medium),
            ("Label Small", styles.label_small),
        ];
        let mut list = column().gap(px(8.)).child(
            row()
                .flex_wrap()
                .justify_between()
                .child(heading("Type scale", 2, t.typography.title_large))
                .child(Switch::new(
                    "emphasis",
                    "Emphasized",
                    self.emphasized,
                    cx.processor(|s, value, _, cx| {
                        s.emphasized = value;
                        cx.notify()
                    }),
                )),
        );
        for (i, (label, style)) in samples.into_iter().enumerate() {
            if i % 3 == 0 {
                list = list.child(Divider::new());
            }
            let metrics = format!(
                "{:.0} / {:.0} px   ·   {:.0}",
                style.size, style.line_height, style.weight.0
            );
            list = list.child(
                row()
                    .w_full()
                    .gap(px(6.))
                    .flex_wrap()
                    .justify_between()
                    .py(px(4.))
                    .when(width < 560. && i < 3, |el| el.flex_col().items_start())
                    .child(div().type_style(style).child(label))
                    .child(
                        div()
                            .type_style(t.typography.body_small)
                            .text_color(t.colors.on_surface_variant)
                            .child(metrics),
                    ),
            );
        }
        page("typography", list)
    }
}

pub(super) fn elevation(t: Theme, width: f32) -> Div {
    let c = t.colors;
    let columns = if width < 660. { 3 } else { 6 };
    let mut content = column().gap(px(32.));
    for (name, tint, shadow) in [
        ("Surface tint", true, false),
        ("Surface tint and shadow", true, true),
        ("Shadow", false, true),
    ] {
        let mut section = column()
            .gap(px(16.))
            .child(heading(name, 2, t.typography.title_large));
        for levels in Elevation::ALL.chunks(columns) {
            let cards = levels.iter().map(|&level| {
                let surface = if tint {
                    level.tinted_surface(&c)
                } else {
                    c.surface
                };
                column()
                    .flex_1()
                    .min_w_0()
                    .min_h(px(112.))
                    .p(px(12.))
                    .rounded(px(t.corners.medium))
                    .bg(surface)
                    .when(shadow && t.elevation && level != Elevation::Level0, |el| {
                        el.shadow(level.shadows(c.shadow))
                    })
                    .child(
                        div()
                            .type_style(t.typography.label_large)
                            .child(format!("Level {}", level as u8)),
                    )
                    .child(
                        div()
                            .type_style(t.typography.body_small)
                            .child(format!("{} dp", level.dp())),
                    )
                    .when(tint, |el| {
                        el.child(
                            column()
                                .flex_1()
                                .items_end()
                                .justify_end()
                                .type_style(t.typography.label_medium)
                                .text_color(c.primary)
                                .child(format!("{:.0}%", level.tint_opacity() * 100.)),
                        )
                    })
            });
            section = section.child(
                row()
                    .gap(px(if width < 400. { 8. } else { 16. }))
                    .children(cards),
            );
        }
        content = content.child(section);
    }
    page("elevation", content)
}
