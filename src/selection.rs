use super::*;
use maui::Toggled;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Check,
    Radio,
    Switch,
}

struct Toggle {
    id: ElementId,
    label: SharedString,
    state: Toggled,
    disabled: bool,
    change: Change<bool>,
}
impl Toggle {
    fn render(self, kind: Kind, t: Theme, w: &mut Window, cx: &mut App) -> Stateful<Div> {
        let c = t.colors;
        let checked = self.state != Toggled::False;
        let fraction = t.motion.sample(
            self.id.clone(),
            u8::from(checked) as f32,
            t.motion.fast_spatial,
            w,
            cx,
        );
        let role = match kind {
            Kind::Check => Role::CheckBox,
            Kind::Radio => Role::RadioButton,
            Kind::Switch => Role::Switch,
        };
        let el = ui::toggle(
            self.id,
            role,
            self.label.clone(),
            self.state,
            self.disabled,
            move |next, w, cx| {
                if kind != Kind::Radio || next {
                    (self.change)(next, w, cx)
                }
            },
        );
        let accent = c.outline.blend(c.primary.opacity(fraction.clamp(0., 1.)));
        let bg = if checked {
            c.primary
        } else {
            maui::transparent_black()
        };
        let body = target(
            el,
            c.on_surface,
            maui::transparent_black(),
            self.disabled,
            t,
        )
        .flex()
        .items_center()
        .min_h(px(44.))
        .gap(px(10.))
        .px(px(6.))
        .rounded(px(t.corners.small))
        .type_style(t.typography.label_large);
        let mark = match kind {
            Kind::Check => center()
                .size(px(20.))
                .rounded(px(4.))
                .border_2()
                .border_color(accent)
                .bg(bg)
                .when(checked, |el| {
                    el.child(
                        if self.state == Toggled::Mixed {
                            Icon::Remove
                        } else {
                            Icon::Check
                        }
                        .draw(16., c.on_primary),
                    )
                }),
            Kind::Radio => center()
                .size(px(20.))
                .rounded_full()
                .border_2()
                .border_color(accent)
                .when(checked, |el| {
                    el.child(div().size(px(10. * fraction)).rounded_full().bg(accent))
                }),
            Kind::Switch => row()
                .rounded_full()
                .w(px(52.))
                .h(px(32.))
                .border_2()
                .border_color(accent)
                .bg(c
                    .surface_container_high
                    .blend(c.primary.opacity(fraction.clamp(0., 1.))))
                .px(px(2.))
                .child(
                    div()
                        .ml(px(20. * fraction))
                        .size(px(18. + 6. * fraction))
                        .rounded_full()
                        .bg(c
                            .outline
                            .blend(c.on_primary.opacity(fraction.clamp(0., 1.)))),
                ),
        };
        body.child(mark).child(self.label)
    }
}
macro_rules! toggle_control {
    ($name:ident,$kind:ident) => {
        #[derive(maui::IntoElement)]
        pub struct $name(Toggle);
        impl $name {
            pub fn new(
                id: impl Into<ElementId>,
                label: impl Into<SharedString>,
                checked: bool,
                change: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                Self(Toggle {
                    id: id.into(),
                    label: label.into(),
                    state: if checked {
                        Toggled::True
                    } else {
                        Toggled::False
                    },
                    disabled: false,
                    change: Rc::new(change),
                })
            }
            pub fn disabled(mut self, value: bool) -> Self {
                self.0.disabled = value;
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(Kind::$kind, Theme::current(w, cx), w, cx)
            }
        }
    };
}
toggle_control!(Checkbox, Check);
toggle_control!(Radio, Radio);
toggle_control!(Switch, Switch);
impl Checkbox {
    pub fn indeterminate(mut self) -> Self {
        self.0.state = Toggled::Mixed;
        self
    }
}

#[derive(Clone, Copy, PartialEq)]
enum GroupKind {
    Segments,
    Radios,
    Tabs,
    Bar,
    Rail,
    Drawer,
}
#[derive(maui::IntoElement)]
struct NavigationIcon {
    selected: bool,
    icon: Icon,
    color: Hsla,
}
impl RenderOnce for NavigationIcon {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let v = t.motion.sample(
            "selection",
            u8::from(self.selected) as f32,
            t.motion.fast_spatial,
            w,
            cx,
        );
        center()
            .w(px(56.))
            .h(px(32.))
            .relative()
            .when(v > 0., |el| {
                el.child(
                    div()
                        .absolute()
                        .h_full()
                        .w(px(24. + 32. * v))
                        .rounded_full()
                        .bg(t.colors.secondary_container.opacity(v.min(1.))),
                )
            })
            .child(self.icon.draw(24., self.color))
    }
}

struct Group {
    choices: ui::ChoiceGroup,
    icons: Vec<Icon>,
    disabled: Vec<usize>,
    label: Option<SharedString>,
    horizontal: Option<bool>,
    expanded: bool,
}
impl Group {
    fn render(self, kind: GroupKind, w: &mut Window, cx: &mut App) -> Stateful<Div> {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let (role, item_role) = match kind {
            GroupKind::Segments => (Role::Group, Role::Button),
            GroupKind::Radios => (Role::RadioGroup, Role::RadioButton),
            GroupKind::Tabs => (Role::TabList, Role::Tab),
            _ => (Role::Navigation, Role::Button),
        };
        let vertical = matches!(
            kind,
            GroupKind::Rail | GroupKind::Drawer | GroupKind::Radios
        );
        let nav = matches!(kind, GroupKind::Rail | GroupKind::Bar);
        let horizontal = self.expanded
            || self
                .horizontal
                .unwrap_or(kind == GroupKind::Bar && w.viewport_size().width >= px(600.));
        let rail_width = if kind == GroupKind::Rail {
            t.motion.sample(
                (self.choices.id().clone(), "rail-width"),
                if self.expanded { 240. } else { 96. },
                t.motion.spatial,
                w,
                cx,
            )
        } else {
            0.
        };
        let mut group = self
            .choices
            .disabled(self.disabled.iter().copied())
            .render_items(item_role, w, cx, |i, label, selected, el| {
                let selected_bg = matches!(
                    kind,
                    GroupKind::Segments | GroupKind::Rail | GroupKind::Bar | GroupKind::Drawer
                );
                let fg = if selected && selected_bg {
                    c.on_secondary_container
                } else if selected {
                    c.primary
                } else {
                    c.on_surface_variant
                };
                let pill = nav && !horizontal && self.icons.get(i).is_some();
                let bg = if selected && selected_bg && !pill {
                    c.secondary_container
                } else {
                    maui::transparent_black()
                };
                let mut item = target(el, fg, bg, self.disabled.contains(&i), t)
                    .flex()
                    .gap(px(6.))
                    .items_center()
                    .min_h(px(44.))
                    .px(px(12.))
                    .py(px(4.))
                    .type_style(t.typography.label_large)
                    .font_weight(FontWeight::MEDIUM)
                    .when(!vertical, |el| el.flex_1().justify_center())
                    .when(matches!(kind, GroupKind::Bar | GroupKind::Rail), |el| {
                        el.when(!horizontal, |el| el.flex_col().gap(px(2.)))
                            .when(kind == GroupKind::Bar || !horizontal, |el| {
                                el.justify_center()
                            })
                            .when(kind == GroupKind::Rail && horizontal, |el| el.w_full())
                            .min_h(px(if horizontal { 48. } else { 60. }))
                            .type_style(match (horizontal, selected) {
                                (true, true) => t.emphasized.label_large,
                                (true, false) => t.typography.label_large,
                                (false, true) => t.emphasized.label_medium,
                                (false, false) => t.typography.label_medium,
                            })
                    })
                    .when(kind != GroupKind::Tabs, |el| {
                        el.rounded(px(t.corners.extra_large))
                    });
                if kind == GroupKind::Radios {
                    item = item.child(
                        center()
                            .size(px(20.))
                            .rounded_full()
                            .border_2()
                            .border_color(fg)
                            .when(selected, |el| {
                                el.child(div().size(px(10.)).rounded_full().bg(fg))
                            }),
                    );
                } else if let Some(icon) = self.icons.get(i) {
                    item = if pill {
                        item.child(NavigationIcon {
                            selected,
                            icon: *icon,
                            color: fg,
                        })
                    } else {
                        item.child(icon.draw(24., fg))
                    };
                } else if kind == GroupKind::Segments && selected {
                    item = item.child(Icon::Check.draw(18., fg));
                }
                item.child(label.clone())
                    .when(kind == GroupKind::Tabs && selected, |el| {
                        el.relative().child(
                            div()
                                .absolute()
                                .bottom_0()
                                .w(relative(0.65))
                                .h(px(3.))
                                .bg(c.primary)
                                .rounded_full(),
                        )
                    })
            })
            .role(role)
            .gap(px(4.))
            .when_some(self.label, |el, label| el.aria_label(label))
            .when(vertical, |el| el.flex_col())
            .when(!vertical, |el| el.w_full());
        group = match kind {
            GroupKind::Segments => group
                .p(px(2.))
                .rounded(px(t.corners.extra_large))
                .border_1()
                .border_color(c.outline),
            GroupKind::Drawer => group
                .w(px(300.))
                .max_w(w.viewport_size().width)
                .h_full()
                .bg(c.surface_container)
                .p(px(12.))
                .overflow_y_scroll(),
            GroupKind::Rail => group
                .w(px(rail_width))
                .flex_none()
                .h_full()
                .p(px(6.))
                .bg(c.surface_container)
                .overflow_y_scroll(),
            GroupKind::Bar => group
                .min_h(px(64.))
                .items_center()
                .bg(c.surface_container)
                .px(px(8.)),
            GroupKind::Tabs => group.border_b_1().border_color(c.outline_variant),
            GroupKind::Radios => group,
        };
        group
    }
}
macro_rules! choice_control {
    ($name:ident,$kind:ident) => {
        #[derive(maui::IntoElement)]
        pub struct $name(Group);
        impl $name {
            pub fn new(
                id: impl Into<ElementId>,
                labels: impl IntoIterator<Item = impl Into<SharedString>>,
                current: usize,
                select: impl Fn(usize, &mut Window, &mut App) + 'static,
            ) -> Self {
                let choices = ui::ChoiceGroup::new(
                    id,
                    labels,
                    Selection::Single(Some(current)),
                    move |value, w, cx| {
                        if let Selection::Single(Some(i)) = value {
                            select(i, w, cx);
                        }
                    },
                );
                Self(Group {
                    choices,
                    icons: Vec::new(),
                    disabled: Vec::new(),
                    label: None,
                    horizontal: None,
                    expanded: false,
                })
            }
            pub fn label(mut self, label: impl Into<SharedString>) -> Self {
                self.0.label = Some(label.into());
                self
            }
            pub fn icons(mut self, icons: impl IntoIterator<Item = Icon>) -> Self {
                self.0.icons = icons.into_iter().collect();
                self
            }
            pub fn disabled(mut self, indices: impl IntoIterator<Item = usize>) -> Self {
                self.0.disabled = indices.into_iter().collect();
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(GroupKind::$kind, w, cx)
            }
        }
    };
}
choice_control!(SegmentedButton, Segments);
choice_control!(RadioGroup, Radios);
choice_control!(Tabs, Tabs);
choice_control!(NavigationBar, Bar);
choice_control!(NavigationRail, Rail);
choice_control!(Drawer, Drawer);
impl SegmentedButton {
    pub fn multiple(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        current: impl IntoIterator<Item = usize>,
        select: impl Fn(std::collections::BTreeSet<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        let choices = ui::ChoiceGroup::new(
            id,
            labels,
            Selection::Multiple(current.into_iter().collect()),
            move |value, w, cx| {
                if let Selection::Multiple(indices) = value {
                    select(indices, w, cx);
                }
            },
        );
        Self(Group {
            choices,
            icons: Vec::new(),
            disabled: Vec::new(),
            label: None,
            horizontal: None,
            expanded: false,
        })
    }
}

#[derive(maui::IntoElement)]
pub struct Slider(ui::RangeControl);
impl Slider {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        range: ValueRange,
        value: f64,
        change: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self(ui::RangeControl::new(
            id,
            label,
            range,
            value,
            move |v, _, w, cx| change(v, w, cx),
        ))
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.0 = self.0.disabled(value);
        self
    }
}
impl RenderOnce for Slider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let rtl = w.system_preferences().right_to_left;
        div()
            .w_full()
            .px(px(14.))
            .when(self.0.is_disabled(), |el| el.opacity(0.38))
            .child(
                self.0
                    .render_with(
                        w,
                        cx,
                        move |start, end| {
                            let (from, to) = end.map_or((0., start), |end| (start, end));
                            maui::canvas(
                                |_, _, _| (),
                                move |b, _, w, _| {
                                    use maui::{Bounds, fill, point, size};
                                    let width = f32::from(b.size.width);
                                    let low = from * width;
                                    let high = to * width;
                                    let mut segment = |a: f32, z: f32, active: bool| {
                                        let left = if rtl { width - z } else { a };
                                        let len = z - a;
                                        if len <= 0. {
                                            return;
                                        }
                                        let outer = px(8_f32.min(len / 2.));
                                        let inside = px(2_f32.min(len / 2.));
                                        let mut corners = [
                                            if a <= 0. { outer } else { inside },
                                            if z >= width { outer } else { inside },
                                        ];
                                        if rtl {
                                            corners.reverse()
                                        }
                                        let [l, r] = corners;
                                        let rect = Bounds::new(
                                            point(b.left() + px(left), b.top()),
                                            size(px(len), b.size.height),
                                        );
                                        w.paint_quad(
                                            fill(
                                                rect,
                                                if active {
                                                    c.primary
                                                } else {
                                                    c.secondary_container
                                                },
                                            )
                                            .corner_radii(maui::Corners {
                                                top_left: l,
                                                top_right: r,
                                                bottom_left: l,
                                                bottom_right: r,
                                            }),
                                        );
                                        if !active && len >= 12. {
                                            let x = if (a <= 0.) != rtl {
                                                rect.left() + px(6.)
                                            } else {
                                                rect.right() - px(10.)
                                            };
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
                                    };
                                    if end.is_some() {
                                        segment(0., low - 8., false);
                                    }
                                    segment(
                                        if end.is_some() { low + 8. } else { 0. },
                                        high - 8.,
                                        true,
                                    );
                                    segment(high + 8., width, false);
                                },
                            )
                            .w_full()
                            .h(px(16.))
                            .into_any_element()
                        },
                        move |el| {
                            el.w(px(4.))
                                .h(px(44.))
                                .ml(px(-2.))
                                .rounded_full()
                                .bg(c.primary)
                                .focus_visible(|s| s.border_1().border_color(c.on_surface))
                        },
                    )
                    .h(px(48.))
                    .w_full(),
            )
    }
}
#[derive(maui::IntoElement)]
pub struct RangeSlider(Slider);
impl RangeSlider {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        range: ValueRange,
        values: (f64, f64),
        change: impl Fn((f64, f64), &mut Window, &mut App) + 'static,
    ) -> Self {
        Self(Slider(
            ui::RangeControl::new(id, label, range, values.0, move |v, u, w, cx| {
                change((v, u.unwrap_or(v)), w, cx)
            })
            .end(values.1),
        ))
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.0 = self.0.disabled(value);
        self
    }
}
impl RenderOnce for RangeSlider {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

/// Default layout for the usable window width, in logical pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavigationLayout {
    Bar,
    Rail,
    Drawer,
}
impl NavigationLayout {
    pub fn for_width(width: maui::Pixels) -> Self {
        if width < px(600.) {
            Self::Bar
        } else if width < px(840.) {
            Self::Rail
        } else {
            Self::Drawer
        }
    }
}
impl NavigationBar {
    pub(crate) fn adapt(self, layout: NavigationLayout) -> AnyElement {
        match layout {
            NavigationLayout::Bar => self.into_any_element(),
            NavigationLayout::Rail => NavigationRail(self.0).into_any_element(),
            NavigationLayout::Drawer => Drawer(self.0).into_any_element(),
        }
    }
}

impl NavigationBar {
    /// Place the icon beside the label. By default this follows the available width.
    pub fn horizontal(mut self, horizontal: bool) -> Self {
        self.0.horizontal = Some(horizontal);
        self
    }
}
impl NavigationRail {
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.0.expanded = expanded;
        self
    }
}
