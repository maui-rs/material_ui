use super::*;
pub use maui::ui::ScrollbarVisibility;
use maui::{
    Animation, AnimationExt, Bounds, PathBuilder, ScrollHandle, UniformListScrollHandle, canvas,
    fill, point, size,
};
use std::time::Duration;

/// A progress value in 0..=1, or an indeterminate activity indicator.
#[derive(maui::IntoElement)]
pub struct ProgressIndicator {
    id: ElementId,
    label: SharedString,
    value: Option<f32>,
    circular: bool,
    wavy: bool,
}
impl ProgressIndicator {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<f32>,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: value.filter(|n| n.is_finite()).map(|n| n.clamp(0., 1.)),
            circular: false,
            wavy: false,
        }
    }
    /// Animate the active portion of the track as a travelling wave.
    pub fn wavy(mut self) -> Self {
        self.wavy = true;
        self
    }
    pub fn circular(mut self) -> Self {
        self.circular = true;
        self
    }
}
impl RenderOnce for ProgressIndicator {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let mut c = t.colors;
        c.primary = t.progress.active.unwrap_or(c.primary);
        c.secondary_container = t.progress.track.unwrap_or(c.secondary_container);
        let rtl = w.system_preferences().right_to_left;
        // Report the actual value immediately, independent of the painted track.
        let value = self.value.map(|value| {
            t.motion
                .sample(
                    (self.id.clone(), "progress"),
                    value,
                    t.motion.slow_effects,
                    w,
                    cx,
                )
                .clamp(0., 1.)
        });
        let host = div()
            .id(self.id)
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .aria_min_numeric_value(0.)
            .aria_max_numeric_value(1.)
            .when_some(self.value, |el, v| el.aria_numeric_value(v as f64))
            .flex_none()
            .when(self.circular, |el| {
                el.size(px(if self.wavy { 48. } else { 40. }))
            })
            .when(!self.circular, |el| {
                el.w_full().h(px(if self.wavy { 12. } else { 4. }))
            });
        let circular = self.circular;
        let wavy = self.wavy;
        let paint = move |el: Div, p: f32| {
            el.child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        use std::f32::consts::TAU;
                        let r = f32::from(b.size.width.min(b.size.height)) / 2.
                            - if wavy { 5. } else { 2. };
                        let length = if circular {
                            TAU * r
                        } else {
                            f32::from(b.size.width) - 4.
                        };
                        if length <= 0. {
                            return;
                        }
                        let gap = 8. / length;
                        let waves = if circular { 5. } else { length / 40. };
                        let mut segment = |from: f32, to: f32, active: bool| {
                            if to <= from {
                                return;
                            }
                            let mut path = PathBuilder::stroke(px(4.)).with_style(
                                maui::PathStyle::Stroke(maui::StrokeOptions {
                                    line_width: 4.,
                                    line_cap: maui::LineCap::Round,
                                    line_join: maui::LineJoin::Round,
                                    ..Default::default()
                                }),
                            );
                            let wave = wavy && active;
                            let steps = if circular || wave {
                                ((to - from) * length / 1.5).ceil().clamp(2., 2048.) as usize
                            } else {
                                1
                            };
                            for i in 0..=steps {
                                let u = from + (to - from) * i as f32 / steps as f32;
                                let bump = if wave {
                                    (TAU * (u * waves - p)).sin() * 3.
                                } else {
                                    0.
                                };
                                let pt = if circular {
                                    let angle = TAU * (u - 0.25);
                                    b.center()
                                        + point(
                                            px((r + bump) * angle.cos()),
                                            px((r + bump) * angle.sin()),
                                        )
                                } else {
                                    point(
                                        b.left() + px(2. + length * if rtl { 1. - u } else { u }),
                                        b.center().y + px(bump),
                                    )
                                };
                                if i == 0 {
                                    path.move_to(pt)
                                } else {
                                    path.line_to(pt)
                                }
                            }
                            if let Ok(path) = path.build() {
                                w.paint_path(
                                    path,
                                    if active {
                                        c.primary
                                    } else {
                                        c.secondary_container
                                    },
                                );
                            }
                        };
                        if circular {
                            let start = if value.is_some() { 0. } else { p };
                            let portion = value.unwrap_or_else(|| 0.4 - 0.3 * (TAU * p).cos());
                            let separation = gap.min(portion * 0.5);
                            segment(start + portion + separation, start + 1. - separation, false);
                            segment(start, start + portion, true);
                        } else if let Some(v) = value {
                            segment(v + gap.min(v), 1., false);
                            segment(0., v, true);
                            if v < 1. - gap / 2. {
                                let x = if rtl { b.left() } else { b.right() - px(4.) };
                                w.paint_quad(
                                    fill(
                                        Bounds::new(
                                            point(x, b.center().y - px(2.)),
                                            size(px(4.), px(4.)),
                                        ),
                                        c.primary,
                                    )
                                    .corner_radii(px(2.)),
                                );
                            }
                        } else {
                            let mut cursor = 0.;
                            for start in [p - 1., p - 0.5, p] {
                                let a = (start * 2.4).clamp(0., 1.);
                                let z = (start * 2.4 + 0.42).clamp(0., 1.);
                                if z > a {
                                    segment(cursor, a - gap, false);
                                    segment(a, z, true);
                                    cursor = z + gap;
                                }
                            }
                            segment(cursor, 1., false);
                        }
                    },
                )
                .size_full(),
            )
        };
        let inner = div().size_full().relative();
        if (value.is_none() || (wavy && value != Some(0.))) && !t.motion.is_disabled() {
            host.child(
                inner
                    .with_animation(
                        "activity",
                        Animation::new(Duration::from_millis(1300)).repeat(),
                        paint,
                    )
                    .while_visible(),
            )
        } else {
            host.child(paint(inner, 0.))
        }
    }
}

/// A vertical viewport with a draggable scrollbar. Use the same handle for
/// programmatic scrolling and to reveal individual rows.
#[derive(maui::IntoElement)]
pub struct ScrollView {
    horizontal: bool,
    scrollbar: ScrollbarVisibility,
    id: ElementId,
    children: Vec<AnyElement>,
    handle: Option<ScrollHandle>,
}
parent!(ScrollView);
impl ScrollView {
    pub fn horizontal(mut self, value: bool) -> Self {
        self.horizontal = value;
        self
    }
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            horizontal: false,
            children: Vec::new(),
            handle: None,
            scrollbar: ScrollbarVisibility::Auto,
        }
    }
    /// Set the scrollbar policy. The thumb hides after scrolling stops by default.
    pub fn scrollbar(mut self, visibility: ScrollbarVisibility) -> Self {
        self.scrollbar = visibility;
        self
    }
    pub fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}
impl RenderOnce for ScrollView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(w, cx);
        let handle = self.handle.unwrap_or_else(|| {
            w.use_keyed_state((self.id.clone(), "scroll"), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        div()
            .id(self.id)
            .size_full()
            .relative()
            .child(
                div()
                    .flex()
                    .when(!self.horizontal, |el| el.flex_col())
                    .id("viewport")
                    .track_scroll(&handle)
                    .when(!self.horizontal, |el| el.overflow_y_scroll())
                    .when(self.horizontal, |el| el.overflow_x_scroll())
                    .size_full()
                    .children(self.children),
            )
            .child(scrollbar(&handle, theme, self.scrollbar, self.horizontal))
    }
}

fn scrollbar(
    handle: impl Into<ui::ScrollPosition>,
    theme: Theme,
    visibility: ScrollbarVisibility,
    horizontal: bool,
) -> ui::Scrollbar {
    let style = theme.scrollbars;
    let base = style.thickness.unwrap_or(5.).max(1.);
    let over = style.hovered.unwrap_or_default();
    let held = style.dragged.unwrap_or_default();
    let resolve = move |input: ui::ControlState| {
        if input.pressed {
            held
        } else if input.hovered {
            over
        } else {
            ScrollbarStyle::default()
        }
    };
    // Keep layout and the hit target stable as the painted thumb grows.
    let widest = base
        .max(over.thickness.unwrap_or(0.))
        .max(held.thickness.unwrap_or(0.));
    let hit = px((widest + 7.).max(12.));
    ui::Scrollbar::with_state("scrollbar", handle, move |b, input, w, _| {
        let active = resolve(input);
        let color = active
            .thumb
            .or(style.thumb)
            .unwrap_or_else(|| theme.colors.on_surface_variant.opacity(0.48));
        let width = px(active.thickness.unwrap_or(base).max(1.));
        let inset = (hit - width) * 0.5;
        let rect = if horizontal {
            Bounds::new(b.origin + point(px(0.), inset), size(b.size.width, width))
        } else {
            Bounds::new(b.origin + point(inset, px(0.)), size(width, b.size.height))
        };
        w.paint_quad(fill(rect, color).corner_radii(width * 0.5));
    })
    .visibility(visibility)
    .horizontal(horizontal)
    .leading(style.leading.unwrap_or(false))
    .dimensions(hit, px(style.min_length.unwrap_or(24.)))
    .track_with_state(move |bounds, input, w, _| {
        if let Some(color) = resolve(input).track.or(style.track) {
            w.paint_quad(fill(bounds, color))
        }
    })
    .when_some(style.fade_duration, |bar, d| bar.fade_duration(d))
    .when(theme.motion.reduced, |bar| {
        bar.fade_duration(Duration::ZERO)
    })
}

/// A virtualized list of equal-height rows with a draggable scroll indicator.
/// Only visible rows and the measurement row are constructed. For variable
/// heights use MAUI's `list` with a `ListState`.
#[derive(maui::IntoElement)]
pub struct ListView {
    scrollbar: ScrollbarVisibility,
    id: ElementId,
    list: maui::UniformList,
    handle: Option<UniformListScrollHandle>,
}
impl ListView {
    /// Use a retained MAUI list state when item heights depend on their content.
    pub fn variable<E: IntoElement>(
        id: impl Into<ElementId>,
        state: &maui::ListState,
        mut build: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> VariableListView {
        VariableListView {
            id: id.into(),
            state: state.clone(),
            visibility: ScrollbarVisibility::Auto,
            list: maui::list(state.clone(), move |i, w, cx| {
                build(i, w, cx).into_any_element()
            }),
        }
    }
    pub fn new<R: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        row: impl Fn(usize, &mut Window, &mut App) -> R + 'static,
    ) -> Self {
        let list = maui::uniform_list("rows", count, move |range, w, cx| {
            range.map(|index| row(index, w, cx)).collect()
        });
        Self {
            id: id.into(),
            list,
            handle: None,
            scrollbar: ScrollbarVisibility::Auto,
        }
    }

    /// Set the scrollbar policy. The thumb hides after scrolling stops by default.
    pub fn scrollbar(mut self, visibility: ScrollbarVisibility) -> Self {
        self.scrollbar = visibility;
        self
    }
    /// Connect an application-owned handle for jumps to a specific row.
    pub fn track(mut self, handle: &UniformListScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}
impl RenderOnce for ListView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            w.use_keyed_state((self.id.clone(), "list-scroll"), cx, |_, _| {
                UniformListScrollHandle::new()
            })
            .read(cx)
            .clone()
        });
        let bar = scrollbar(
            &handle.0.borrow().base_handle,
            Theme::current(w, cx),
            self.scrollbar,
            false,
        );
        div()
            .id(self.id)
            .size_full()
            .relative()
            .child(self.list.track_scroll(&handle).size_full())
            .child(bar)
    }
}

#[derive(maui::IntoElement)]
pub struct VariableListView {
    id: ElementId,
    state: maui::ListState,
    list: maui::List,
    visibility: ScrollbarVisibility,
}
impl VariableListView {
    pub fn scrollbar(mut self, visibility: ScrollbarVisibility) -> Self {
        self.visibility = visibility;
        self
    }
}
impl RenderOnce for VariableListView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .size_full()
            .relative()
            .child(self.list.size_full())
            .child(scrollbar(
                &self.state,
                Theme::current(w, cx),
                self.visibility,
                false,
            ))
    }
}
