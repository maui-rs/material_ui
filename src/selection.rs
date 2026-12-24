use super::*;
use maui::Toggled;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Check,
    Radio,
    Switch,
}

struct Toggle {
    focus: Option<maui::FocusHandle>,
    id: ElementId,
    label: SharedString,
    state: Toggled,
    disabled: bool,
    change: Change<bool>,
}
impl Toggle {
    fn render(
        self,
        kind: Kind,
        t: Theme,
        w: &mut Window,
        cx: &mut App,
        tile: Option<Option<SharedString>>,
    ) -> Stateful<Div> {
        let c = t.colors;
        let checked = self.state != Toggled::False;
        let fraction = t.motion.sample(
            self.id.clone(),
            u8::from(checked) as f32,
            t.motion.fast_spatial,
            w,
            cx,
        );
        let mixed = (kind == Kind::Check).then(|| {
            t.motion.state(
                (self.id.clone(), "indeterminate"),
                self.state == Toggled::Mixed,
                w,
                cx,
            )
        });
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
        let el = el.when_some(self.focus, |el, f| el.track_focus(&f));
        let accent = c.outline.blend(c.primary.opacity(fraction.clamp(0., 1.)));
        let bg = c.primary.opacity(fraction.clamp(0., 1.));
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
                .when(fraction > 0., |el| {
                    let size = 16. * fraction.min(1.1);
                    let color = c.on_primary.opacity(fraction.min(1.));
                    el.child(icon_pair(
                        Icon::Check.draw(size, color).into_any_element(),
                        Icon::Remove.draw(size, color).into_any_element(),
                        16.,
                        mixed.unwrap_or_default(),
                    ))
                }),
            Kind::Radio => center()
                .size(px(20.))
                .rounded_full()
                .border_2()
                .border_color(accent)
                .when(fraction > 0., |el| {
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
        if let Some(subtitle) = tile {
            let mut title = column()
                .flex_1()
                .min_w_0()
                .type_style(t.typography.body_large)
                .child(self.label);
            if let Some(subtitle) = subtitle {
                title = title.child(
                    div()
                        .text_color(c.on_surface_variant)
                        .type_style(t.typography.body_medium)
                        .child(subtitle),
                );
            }
            let body = body
                .w_full()
                .px(px(16.))
                .py(px(8.))
                .min_h(px(t.list_tiles.min_height.unwrap_or(56.)));
            if kind == Kind::Radio {
                body.child(mark).child(title)
            } else {
                body.child(title).child(mark)
            }
        } else {
            body.child(mark).child(self.label)
        }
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
                    focus: None,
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
            pub fn track_focus(mut self, focus: &maui::FocusHandle) -> Self {
                self.0.focus = Some(focus.clone());
                self
            }
            pub fn disabled(mut self, value: bool) -> Self {
                self.0.disabled = value;
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0
                    .render(Kind::$kind, Theme::current(w, cx), w, cx, None)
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
// Capture the destination in prepaint, then paint behind all the items.
// Coordinates are local to the group so scrolling a rail or the surrounding
// page does not retarget the spring. RTL and mixed item widths need no math.
#[derive(Clone, Default)]
struct Indicator(Rc<std::cell::Cell<Option<maui::Bounds<maui::Pixels>>>>);
impl Indicator {
    fn marker(&self) -> impl IntoElement + use<> {
        let target = self.0.clone();
        maui::canvas(
            move |bounds, _, _| target.set(Some(bounds)),
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
    fn background(
        &self,
        motion: MotionScheme,
        color: Hsla,
        radius: f32,
        horizontal: bool,
    ) -> impl IntoElement + use<> {
        let target = self.0.clone();
        maui::canvas(
            |_, _, _| {},
            move |bounds, _, w, cx| {
                let Some(to) = target.get() else { return };
                // A layout switch replaces the stacked pill with a full row.
                // Never carry its old geometry across that breakpoint.
                let mut sample = |key: &'static str, value| {
                    px(motion.sample(
                        (key, usize::from(horizontal)),
                        f32::from(value),
                        motion.spatial,
                        w,
                        cx,
                    ))
                };
                let relative = to.origin - bounds.origin;
                let origin = bounds.origin
                    + maui::point(
                        sample("indicator-x", relative.x),
                        sample("indicator-y", relative.y),
                    );
                let size = maui::size(
                    sample("indicator-w", to.size.width),
                    sample("indicator-h", to.size.height),
                );
                let rect = maui::Bounds::new(origin, size);
                w.paint_quad(maui::fill(rect, color).corner_radii(px(radius)));
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}

struct Group {
    choices: ui::ChoiceGroup,
    motion: Option<MotionScheme>,
    icons: Vec<(AnyElement, Option<AnyElement>)>,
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
        let (container, indicator) = match kind {
            GroupKind::Bar => (t.navigation_bar.background, t.navigation_bar.indicator),
            GroupKind::Rail => (t.navigation_rail.background, t.navigation_rail.indicator),
            _ => (None, None),
        };
        let indicator = indicator.unwrap_or(c.secondary_container);
        let horizontal = self.expanded
            || self
                .horizontal
                .unwrap_or(kind == GroupKind::Bar && w.viewport_size().width >= px(600.));
        let motion = t.motion.resolve(self.motion);
        let rail_width = if kind == GroupKind::Rail {
            motion.sample(
                (self.choices.id().clone(), "rail-width"),
                NavigationRail::width(self.expanded),
                motion.spatial,
                w,
                cx,
            )
        } else {
            0.
        };
        let tabs = kind == GroupKind::Tabs;
        let moving = (nav || tabs || kind == GroupKind::Drawer)
            && motion.selection == SelectionTransition::Slide
            && !motion.reduced;
        let shared = moving.then(Indicator::default);
        let container_el = div().relative().when_some(shared.as_ref(), |el, shared| {
            let (color, radius) = if tabs {
                (c.primary, 1.5)
            } else {
                (indicator, t.corners.extra_large)
            };
            el.child(shared.background(motion, color, radius, horizontal))
        });
        let id = self.choices.id().clone();
        let mut icons = self.icons.into_iter();
        let mut group = self
            .choices
            .disabled(self.disabled.iter().copied())
            .render_items_in(
                container_el,
                item_role,
                w,
                cx,
                |i, label, selected, el, w, cx| {
                    let selected_bg = matches!(
                        kind,
                        GroupKind::Segments | GroupKind::Rail | GroupKind::Bar | GroupKind::Drawer
                    );
                    let active = w.with_id(id.clone(), |w| {
                        motion.state(("choice-active", i), selected, w, cx)
                    });
                    let selected_color = if selected_bg {
                        c.on_secondary_container
                    } else {
                        c.primary
                    };
                    let fg = mix_color(c.on_surface_variant, selected_color, active);
                    let icon = icons.next().map(|(icon, other)| match other {
                        Some(other) => icon_pair(icon, other, 24., active).into_any_element(),
                        None => icon,
                    });
                    let pill = nav && !horizontal && icon.is_some();
                    let scale_row = (nav || kind == GroupKind::Drawer)
                        && !pill
                        && !motion.reduced
                        && motion.selection == SelectionTransition::Scale;
                    let bg = if selected_bg && !pill && !moving && !scale_row && active > 0. {
                        indicator.opacity(active)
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
                        .when(nav, |el| {
                            let (mut label, emphasized) = if horizontal {
                                (t.typography.label_large, t.emphasized.label_large)
                            } else {
                                (t.typography.label_medium, t.emphasized.label_medium)
                            };
                            label.weight.0 += (emphasized.weight.0 - label.weight.0) * active;
                            label.tracking += (emphasized.tracking - label.tracking) * active;
                            label.size += (emphasized.size - label.size) * active;
                            label.line_height +=
                                (emphasized.line_height - label.line_height) * active;
                            el.when(!horizontal, |el| {
                                // Stacked labels can use the full width below the indicator.
                                el.flex_col().px(px(0.)).gap(px(2.)).text_center()
                            })
                            .when(kind == GroupKind::Bar, |el| el.min_w_0().flex_auto())
                            .when(kind == GroupKind::Bar || !horizontal, |el| {
                                el.justify_center()
                            })
                            .when(kind == GroupKind::Rail && horizontal, |el| el.w_full())
                            .min_h(px(if horizontal { 48. } else { 60. }))
                            .type_style(label)
                        })
                        .when(kind != GroupKind::Tabs, |el| {
                            el.rounded(px(t.corners.extra_large))
                        });
                    let marker = shared.as_ref().filter(|_| selected);
                    if !tabs
                        && !pill
                        && let Some(marker) = marker
                    {
                        item = item.relative().child(marker.marker());
                    } else if scale_row && active > 0. {
                        let inset = relative(0.28 * (1. - active));
                        item = item.relative().child(
                            div()
                                .absolute()
                                .left(inset)
                                .right(inset)
                                .top_0()
                                .bottom_0()
                                .rounded(px(t.corners.extra_large))
                                .bg(indicator.opacity(active)),
                        );
                    }
                    if kind == GroupKind::Radios {
                        item = item.child(
                            center()
                                .size(px(20.))
                                .rounded_full()
                                .border_2()
                                .border_color(fg)
                                .when(active > 0., |el| {
                                    el.child(div().size(px(10. * active)).rounded_full().bg(fg))
                                }),
                        );
                    } else if let Some(icon) = icon {
                        item = if pill {
                            let scale = motion.selection == SelectionTransition::Scale;
                            let size = if motion.selection == SelectionTransition::Fade {
                                24.
                            } else {
                                24. + 10. * active * (1. - active)
                            };
                            item.child(
                                center()
                                    .w(px(56.))
                                    .h(px(32.))
                                    .relative()
                                    .when_some(marker, |el, marker| el.child(marker.marker()))
                                    .when(!moving && active > 0., |el| {
                                        el.child(
                                            div()
                                                .absolute()
                                                .h_full()
                                                .w(px(if scale { 24. + 32. * active } else { 56. }))
                                                .rounded_full()
                                                .bg(indicator.opacity(active)),
                                        )
                                    })
                                    .text_color(fg)
                                    .child(ui::scope(IconSize(size), icon)),
                            )
                        } else {
                            item.child(icon)
                        };
                    } else if kind == GroupKind::Segments && active > 0. {
                        item = item
                            .gap(px(6. * active))
                            .child(Icon::Check.draw(18. * active, fg.opacity(active)));
                    }
                    item.child(label.clone()).when(
                        tabs && (marker.is_some() || (!moving && active > 0.)),
                        |el| {
                            let scale = if motion.selection == SelectionTransition::Scale {
                                active
                            } else {
                                1.
                            };
                            el.relative().child(
                                div()
                                    .absolute()
                                    .bottom_0()
                                    .w(relative(0.65 * scale))
                                    .h(px(3.))
                                    .when_some(marker, |el, shared| el.child(shared.marker()))
                                    .when(!moving, |el| el.bg(c.primary.opacity(active)))
                                    .rounded_full(),
                            )
                        },
                    )
                },
            )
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
                .bg(container.unwrap_or(c.surface_container))
                .p(px(12.))
                .overflow_y_scroll(),
            GroupKind::Rail => group
                .w(px(rail_width))
                .flex_none()
                .h_full()
                .p(px(4.))
                .bg(container.unwrap_or(c.surface_container))
                .overflow_y_scroll(),
            GroupKind::Bar => group
                .min_h(px(64.))
                .flex_none()
                .gap(px(0.))
                .items_center()
                .bg(container.unwrap_or(c.surface_container))
                .px(px(4.)),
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
                    motion: None,
                })
            }
            /// Bind to values rather than positions so reordering cannot change the selection.
            pub fn entries<T: Clone + PartialEq + 'static>(
                id: impl Into<ElementId>,
                entries: impl IntoIterator<Item = MenuEntry<T>>,
                value: Option<T>,
                change: impl Fn(T, &mut Window, &mut App) + 'static,
            ) -> Self {
                let entries: Vec<_> = entries.into_iter().collect();
                let labels: Vec<_> = entries.iter().map(|e| e.label.clone()).collect();
                let disabled: Vec<_> = entries
                    .iter()
                    .enumerate()
                    .filter_map(|(i, e)| e.disabled.then_some(i))
                    .collect();
                let selected = entries
                    .iter()
                    .position(|e| value.as_ref() == Some(&e.value));
                let icons = if entries.iter().any(|e| e.icon.is_some()) {
                    entries
                        .iter()
                        .map(|e| (div().children(e.icon).into_any_element(), None))
                        .collect()
                } else {
                    vec![]
                };
                let choices = ui::ChoiceGroup::new(
                    id,
                    labels,
                    Selection::Single(selected),
                    move |sel, w, cx| {
                        if let Selection::Single(Some(i)) = sel {
                            change(entries[i].value.clone(), w, cx)
                        }
                    },
                );
                Self(Group {
                    choices,
                    icons,
                    disabled,
                    label: None,
                    horizontal: None,
                    expanded: false,
                    motion: None,
                })
            }
            /// Override the selection motion and, for a modal drawer, the panel transition.
            pub fn motion(mut self, motion: MotionScheme) -> Self {
                self.0.motion = Some(motion);
                self
            }
            pub fn label(mut self, label: impl Into<SharedString>) -> Self {
                self.0.label = Some(label.into());
                self
            }
            /// Supply one element per choice, for example an `Icon` or a
            /// `Badge` over an icon. The labels remain the accessible names.
            pub fn icons(mut self, icons: impl IntoIterator<Item = impl IntoElement>) -> Self {
                self.0.icons = icons
                    .into_iter()
                    .map(|icon| (icon.into_any_element(), None))
                    .collect();
                self
            }
            /// Supply an unselected and selected glyph per choice.
            pub fn icon_pairs<A: IntoElement, B: IntoElement>(
                mut self,
                pairs: impl IntoIterator<Item = (A, B)>,
            ) -> Self {
                self.0.icons = pairs
                    .into_iter()
                    .map(|(a, b)| (a.into_any_element(), Some(b.into_any_element())))
                    .collect();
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

impl Drawer {
    /// Open a modal drawer at the leading edge. Selecting a destination
    /// closes it and returns the index. Dismissing it returns `None`.
    pub fn show(
        label: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(Box<dyn Fn(usize, &mut Window, &mut App)>) -> Self + 'static,
    ) -> ui::Presentation<usize> {
        let label = label.into();
        let chosen = Rc::new(std::cell::Cell::new(None));
        w.present_surface(cx, move |answer, w, cx| {
            let select = answer.clone();
            let result = chosen.clone();
            let mut drawer = build(Box::new(move |index, w, _| {
                if select.finish(index, w) {
                    result.set(Some(index));
                }
            }));
            if let Some(index) = chosen.get() {
                drawer.0.choices = drawer.0.choices.selection(Selection::Single(Some(index)));
            }
            let id = (drawer.0.choices.id().clone(), "modal");
            let t = Theme::current(w, cx);
            let motion = t.motion.resolve(drawer.0.motion);
            let frame = motion.present(&answer, w, cx);
            let direction = if w.system_preferences().right_to_left {
                1.
            } else {
                -1.
            };
            let modal = ui::Modal::new(id, label.clone(), drawer, move |w, _| {
                answer.dismiss(w);
            })
            .placement(ui::ModalPlacement::Start);
            frame.apply(modal, t, motion, maui::point(direction, 0.))
        })
    }
}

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
            motion: None,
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
                    .motion(t.motion.spring(t.motion.slow_effects))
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
                                                    t.sliders.active.unwrap_or(c.primary)
                                                } else {
                                                    t.sliders
                                                        .inactive
                                                        .unwrap_or(c.secondary_container)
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
                                                    t.sliders.active.unwrap_or(c.primary),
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
                                .bg(t.sliders.active.unwrap_or(c.primary))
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
    /// Width in logical pixels after the expansion animation settles.
    pub const fn width(expanded: bool) -> f32 {
        if expanded { 240. } else { 96. }
    }

    pub fn expanded(mut self, expanded: bool) -> Self {
        self.0.expanded = expanded;
        self
    }
}

/// Share between a tab strip and page view. Retain this handle in your view.
#[derive(Clone)]
pub struct TabController {
    count: usize,
    current: Rc<std::cell::Cell<usize>>,
    change: Option<Change<usize>>,
}
impl TabController {
    pub fn new(count: usize, initial: usize) -> Self {
        assert!(
            initial < count,
            "a tab controller needs a valid initial tab"
        );
        Self {
            count,
            current: Rc::new(std::cell::Cell::new(initial)),
            change: None,
        }
    }
    pub fn on_change(mut self, handler: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.change = Some(Rc::new(handler));
        self
    }
    pub fn index(&self) -> usize {
        self.current.get()
    }
    pub fn select(&self, index: usize, w: &mut Window, cx: &mut App) {
        if index < self.count && self.current.replace(index) != index {
            w.refresh();
            if let Some(f) = &self.change {
                f(index, w, cx)
            }
        }
    }
}
impl Tabs {
    pub fn controlled(
        id: impl Into<ElementId>,
        labels: impl IntoIterator<Item = impl Into<SharedString>>,
        controller: &TabController,
    ) -> Self {
        let labels: Vec<_> = labels.into_iter().collect();
        assert_eq!(labels.len(), controller.count);
        let tabs = controller.clone();
        Self::new(id, labels, tabs.index(), move |i, w, cx| {
            tabs.select(i, w, cx)
        })
    }
}
#[derive(maui::IntoElement)]
pub struct TabBarView(ui::PageView);
impl TabBarView {
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        controller: &TabController,
        build: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let tabs = controller.clone();
        Self(ui::PageView::new(
            id,
            tabs.count,
            tabs.index(),
            build,
            move |i, w, cx| tabs.select(i, w, cx),
        ))
    }
}
impl RenderOnce for TabBarView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = Theme::current(w, cx).motion;
        self.0.motion((!motion.reduced).then_some(motion.spatial))
    }
}

macro_rules! tile {
    ($name:ident,$control:ident,$kind:ident) => {
        #[derive(maui::IntoElement)]
        pub struct $name {
            toggle: Toggle,
            subtitle: Option<SharedString>,
        }
        impl $name {
            pub fn new(
                id: impl Into<ElementId>,
                title: impl Into<SharedString>,
                checked: bool,
                change: impl Fn(bool, &mut Window, &mut App) + 'static,
            ) -> Self {
                Self {
                    toggle: $control::new(id, title, checked, change).0,
                    subtitle: None,
                }
            }
            pub fn subtitle(mut self, text: impl Into<SharedString>) -> Self {
                self.subtitle = Some(text.into());
                self
            }
            pub fn track_focus(mut self, focus: &maui::FocusHandle) -> Self {
                self.toggle.focus = Some(focus.clone());
                self
            }
            pub fn disabled(mut self, value: bool) -> Self {
                self.toggle.disabled = value;
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.toggle.render(
                    Kind::$kind,
                    Theme::current(w, cx),
                    w,
                    cx,
                    Some(self.subtitle),
                )
            }
        }
    };
}
tile!(SwitchListTile, Switch, Switch);
tile!(CheckboxListTile, Checkbox, Check);
tile!(RadioListTile, Radio, Radio);
