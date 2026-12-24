use super::*;
use maui::Toggled;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Check,
    Radio,
    Switch,
}

/// Adaptive switches use a sliding, constant-size thumb on Apple hosts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SwitchStyle {
    #[default]
    Material,
    Adaptive,
    Cupertino,
}
impl SwitchStyle {
    fn resolve(self, cx: &App) -> Self {
        match self {
            Self::Adaptive
                if matches!(
                    cx.platform_info().os,
                    maui::OperatingSystem::Ios | maui::OperatingSystem::Mac
                ) =>
            {
                Self::Cupertino
            }
            Self::Adaptive => Self::Material,
            style => style,
        }
    }
}
struct Toggle {
    switch_style: Option<SwitchStyle>,
    focus: Option<maui::FocusHandle>,
    id: ElementId,
    label: SharedString,
    state: Toggled,
    hide_label: bool,
    error: bool,
    leading: Option<bool>,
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
        let drag = (kind == Kind::Switch && !self.disabled).then(|| {
            let change = self.change.clone();
            ui::drag_region(
                (self.id.clone(), "switch-drag"),
                w,
                cx,
                |_, _| Some(maui::DragConstraint::Axis(maui::Axis::Horizontal)),
                move |e, _, w, cx| {
                    let dx = f32::from(e.position.x - e.start_position.x);
                    let next = (dx > 0.) ^ w.system_preferences().right_to_left;
                    if e.phase == maui::TouchPhase::Ended && dx.abs() >= 6. && next != checked {
                        change(next, w, cx);
                    }
                },
            )
        });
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
        let el = el
            .aria_invalid(self.error)
            .relative()
            .children(drag)
            .when_some(self.focus, |el, f| el.track_focus(&f));
        let mut c = c;
        c.primary = t.selection.active.unwrap_or(c.primary);
        c.outline = t.selection.inactive.unwrap_or(c.outline);
        if self.error {
            c.primary = t.selection.error.unwrap_or(c.error);
            c.outline = c.primary;
        }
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
        .min_h(px(44_f32.max(t.minimum_target())))
        .min_w(px(t.minimum_target()))
        .gap(px(10.))
        .px(px(6.))
        .rounded(px(t.corners.small))
        .type_style(t.typography.label_large);
        let switch_style = self
            .switch_style
            .or(t.selection.switch_style)
            .unwrap_or_default()
            .resolve(cx);
        let mark = match kind {
            Kind::Switch if switch_style == SwitchStyle::Cupertino => {
                let pos = fraction.clamp(0., 1.);
                let track = mix_color(
                    c.on_surface
                        .opacity(if t.high_contrast { 0.55 } else { 0.22 }),
                    c.primary,
                    pos,
                );
                row()
                    .flex_none()
                    .rounded_full()
                    .w(px(51.))
                    .h(px(31.))
                    .bg(track)
                    .px(px(2.))
                    .child(
                        div()
                            .ml(px(20. * pos))
                            .size(px(27.))
                            .rounded_full()
                            .bg(t.foreground_on(maui::white(), track))
                            .shadow_sm(),
                    )
            }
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
            if self.leading.unwrap_or(kind == Kind::Radio) {
                body.child(mark).child(title)
            } else {
                body.child(title).child(mark)
            }
        } else {
            body.child(mark)
                .when(!self.hide_label, |el| el.child(self.label))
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
                    switch_style: None,
                    focus: None,
                    hide_label: false,
                    error: false,
                    leading: None,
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
            pub fn error(mut self, enabled: bool) -> Self {
                self.0.error = enabled;
                self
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
impl Switch {
    pub fn style(mut self, style: SwitchStyle) -> Self {
        self.0.switch_style = Some(style);
        self
    }
    pub fn adaptive(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(id, label, value, change).style(SwitchStyle::Adaptive)
    }
}
impl SwitchListTile {
    pub fn style(mut self, style: SwitchStyle) -> Self {
        self.toggle.switch_style = Some(style);
        self
    }
    pub fn adaptive(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self::new(id, label, value, change).style(SwitchStyle::Adaptive)
    }
}
impl Checkbox {
    pub fn hide_label(mut self) -> Self {
        self.0.hide_label = true;
        self
    }
    /// Cycle unchecked, checked, mixed, then unchecked.
    pub fn tristate(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        value: Option<bool>,
        change: impl Fn(Option<bool>, &mut Window, &mut App) + 'static,
    ) -> Self {
        let next = match value {
            Some(false) => Some(true),
            Some(true) => None,
            None => Some(false),
        };
        let field = Self::new(id, label, value.unwrap_or(false), move |_, w, cx| {
            change(next, w, cx)
        });
        if value.is_none() {
            field.indeterminate()
        } else {
            field
        }
    }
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
struct Indicator(
    Rc<std::cell::RefCell<std::collections::BTreeMap<usize, maui::Bounds<maui::Pixels>>>>,
);
impl Indicator {
    fn marker(&self, index: usize) -> impl IntoElement + use<> {
        let target = self.0.clone();
        maui::canvas(
            move |bounds, _, _| {
                target.borrow_mut().insert(index, bounds);
            },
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
        selected: Rc<std::cell::Cell<usize>>,
        progress: Option<ui::PageProgress>,
    ) -> impl IntoElement + use<> {
        let target = self.0.clone();
        maui::canvas(
            |_, _, _| {},
            move |bounds, _, w, cx| {
                let rects = target.borrow();
                let Some(to) = rects.get(&selected.get()).copied() else {
                    return;
                };
                if let Some((index, offset)) = progress.as_ref().and_then(|p| p.position())
                    && index == selected.get()
                {
                    let position = (index as f64 + f64::from(offset)).max(0.);
                    let lo = position.floor() as usize;
                    let hi = position.ceil() as usize;
                    if let (Some(a), Some(b)) = (rects.get(&lo), rects.get(&hi)) {
                        let f = position.fract() as f32;
                        let rect = maui::Bounds::new(
                            a.origin + (b.origin - a.origin) * f,
                            maui::size(
                                a.size.width + (b.size.width - a.size.width) * f,
                                a.size.height + (b.size.height - a.size.height) * f,
                            ),
                        );
                        w.paint_quad(maui::fill(rect, color).corner_radii(px(radius)));
                        return;
                    }
                }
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

#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum NavigationLabels {
    #[default]
    Always,
    Selected,
    Never,
}
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub enum NavigationAlignment {
    #[default]
    Start,
    Center,
    End,
}
#[derive(Default)]
struct GroupStyle {
    before: std::collections::BTreeMap<usize, Vec<AnyElement>>,
    hide_check: bool,
    vertical: bool,
    scrollable: bool,
    secondary: bool,
    labels: NavigationLabels,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    alignment: NavigationAlignment,
    width: Option<f32>,
    tips: Vec<SharedString>,
}
struct Group {
    style: GroupStyle,
    choices: ui::ChoiceGroup,
    tabs: Option<TabController>,
    motion: Option<MotionScheme>,
    icons: Vec<(AnyElement, Option<AnyElement>)>,
    disabled: Vec<usize>,
    label: Option<SharedString>,
    horizontal: Option<bool>,
    expanded: bool,
}
impl Group {
    fn render(mut self, kind: GroupKind, w: &mut Window, cx: &mut App) -> Stateful<Div> {
        let t = Theme::current(w, cx);
        let c = t.colors;
        if let Some(controller) = &self.tabs {
            controller.reconcile(&self.disabled, w, cx);
            self.choices = self
                .choices
                .selection(Selection::Single(controller.active_index()));
        }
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
        let vertical = vertical || self.style.vertical;
        let nav = matches!(kind, GroupKind::Rail | GroupKind::Bar);
        let (container, indicator) = match kind {
            GroupKind::Bar => (t.navigation_bar.background, t.navigation_bar.indicator),
            GroupKind::Rail => (t.navigation_rail.background, t.navigation_rail.indicator),
            GroupKind::Drawer => (t.drawers.background, t.drawers.indicator),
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
                self.style
                    .width
                    .unwrap_or_else(|| NavigationRail::width(self.expanded)),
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
        let selected_index = Rc::new(std::cell::Cell::new(usize::MAX));
        let progress = self.tabs.as_ref().map(|c| c.progress.clone());
        let container_el = div().relative().children(self.style.leading).when_some(
            shared.as_ref(),
            |el, shared| {
                let (color, radius) = if tabs {
                    (t.tabs.indicator.unwrap_or(c.primary), 1.5)
                } else {
                    (indicator, t.corners.extra_large)
                };
                el.child(shared.background(
                    motion,
                    color,
                    radius,
                    horizontal,
                    selected_index.clone(),
                    progress,
                ))
            },
        );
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
                    if selected {
                        selected_index.set(i);
                    }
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
                    let has_icon = icon.is_some();
                    let mut item = target(el, fg, bg, self.disabled.contains(&i), t)
                        .flex()
                        .gap(px(6.))
                        .items_center()
                        .min_h(px(44_f32.max(t.minimum_target())))
                        .px(px(12.))
                        .py(px(4.))
                        .type_style(t.typography.label_large)
                        .font_weight(FontWeight::MEDIUM)
                        .when_some(
                            self.style
                                .tips
                                .get(i)
                                .filter(|tip| !tip.is_empty())
                                .cloned(),
                            |el, tip| {
                                el.aria_description(tip.clone())
                                    .when(t.tooltips.visible != Some(false), |el| {
                                        el.relative().child(Tooltip::for_parent(tip))
                                    })
                            },
                        )
                        .when(!vertical && !self.style.scrollable, |el| {
                            el.flex_1().justify_center()
                        })
                        .when(self.style.scrollable, |el| el.flex_none().justify_center())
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
                    let marker = shared
                        .as_ref()
                        .filter(|_| selected || (tabs && self.tabs.is_some()));
                    if !tabs
                        && !pill
                        && let Some(marker) = marker
                    {
                        item = item.relative().child(marker.marker(i));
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
                                    .when_some(marker, |el, marker| el.child(marker.marker(i)))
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
                    } else if kind == GroupKind::Segments && !self.style.hide_check && active > 0. {
                        item = item
                            .gap(px(6. * active))
                            .child(Icon::Check.draw(18. * active, fg.opacity(active)));
                    }
                    let show_label = !has_icon
                        || match self.style.labels {
                            NavigationLabels::Always => true,
                            NavigationLabels::Selected => selected,
                            NavigationLabels::Never => false,
                        };
                    let item = item.when(show_label, |el| el.child(label.clone())).when(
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
                                    .w(relative(if self.style.secondary {
                                        scale
                                    } else {
                                        0.65 * scale
                                    }))
                                    .h(px(t.tabs.height.unwrap_or(if self.style.secondary {
                                        2.
                                    } else {
                                        3.
                                    })))
                                    .when_some(marker, |el, shared| el.child(shared.marker(i)))
                                    .when(!moving, |el| {
                                        el.bg(t.tabs.indicator.unwrap_or(c.primary).opacity(active))
                                    })
                                    .rounded_full(),
                            )
                        },
                    );
                    if let Some(before) = self.style.before.remove(&i) {
                        column()
                            .w_full()
                            .flex_none()
                            .children(before)
                            .child(item)
                            .into_any_element()
                    } else {
                        item.into_any_element()
                    }
                },
            )
            .role(role)
            .children(self.style.trailing)
            .when(self.style.alignment == NavigationAlignment::Center, |el| {
                el.justify_center()
            })
            .when(self.style.alignment == NavigationAlignment::End, |el| {
                el.justify_end()
            })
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
                .w(px(self.style.width.or(t.drawers.width).unwrap_or(300.)))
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
            GroupKind::Tabs => group
                .when(self.style.scrollable, |el| el.overflow_x_scroll())
                .border_b_1()
                .border_color(c.outline_variant),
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
                    tabs: None,
                    style: GroupStyle::default(),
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
                    tabs: None,
                    style: GroupStyle::default(),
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
            pub fn labels(mut self, labels: NavigationLabels) -> Self {
                self.0.style.labels = labels;
                self
            }
            pub fn leading(mut self, el: impl IntoElement) -> Self {
                self.0.style.leading = Some(el.into_any_element());
                self
            }
            pub fn trailing(mut self, el: impl IntoElement) -> Self {
                self.0.style.trailing = Some(el.into_any_element());
                self
            }
            pub fn alignment(mut self, alignment: NavigationAlignment) -> Self {
                self.0.style.alignment = alignment;
                self
            }
            pub fn descriptions(
                mut self,
                tips: impl IntoIterator<Item = impl Into<SharedString>>,
            ) -> Self {
                self.0.style.tips = tips.into_iter().map(Into::into).collect();
                self
            }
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

impl Tabs {
    pub fn scrollable(mut self, value: bool) -> Self {
        self.0.style.scrollable = value;
        self
    }
    pub fn secondary(mut self, value: bool) -> Self {
        self.0.style.secondary = value;
        self
    }
}
impl Drawer {
    /// Insert arbitrary content without changing the indices of destinations.
    pub fn before(mut self, index: usize, content: impl IntoElement) -> Self {
        self.0
            .style
            .before
            .entry(index)
            .or_default()
            .push(content.into_any_element());
        self
    }
    pub fn section(self, index: usize, title: impl Into<SharedString>) -> Self {
        self.before(
            index,
            div()
                .px(px(16.))
                .py(px(12.))
                .font_weight(FontWeight::MEDIUM)
                .child(title.into()),
        )
    }
    pub fn divider(self, index: usize) -> Self {
        self.before(index, Divider::new())
    }
    /// Use the drawer's layout and dismissal behavior with a custom body.
    pub fn custom(id: impl Into<ElementId>, body: impl IntoElement) -> Self {
        Self::new(id, std::iter::empty::<SharedString>(), 0, |_, _, _| {}).leading(body)
    }
    pub fn width(mut self, width: f32) -> Self {
        self.0.style.width = Some(width.max(1.));
        self
    }
    /// Open a modal drawer at the leading edge. Selecting a destination
    /// closes it and returns the index. Dismissing it returns `None`.
    pub fn show(
        label: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(Box<dyn Fn(usize, &mut Window, &mut App)>) -> Self + 'static,
    ) -> ui::Presentation<usize> {
        Self::show_at(label, ui::ModalPlacement::Start, w, cx, build)
    }
    pub fn show_at(
        label: impl Into<SharedString>,
        side: ui::ModalPlacement,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(Box<dyn Fn(usize, &mut Window, &mut App)>) -> Self + 'static,
    ) -> ui::Presentation<usize> {
        assert!(matches!(
            side,
            ui::ModalPlacement::Start | ui::ModalPlacement::End
        ));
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
            let direction =
                if w.system_preferences().right_to_left ^ matches!(side, ui::ModalPlacement::End) {
                    1.
                } else {
                    -1.
                };
            let modal = ui::Modal::new(id, label.clone(), drawer, move |w, _| {
                answer.dismiss(w);
            })
            .placement(side);
            frame.apply(modal, t, motion, maui::point(direction, 0.))
        })
    }
}

impl SegmentedButton {
    pub fn minimum_selected(mut self, count: usize) -> Self {
        self.0.choices = self.0.choices.minimum_selected(count);
        self
    }
    pub fn vertical(mut self, value: bool) -> Self {
        self.0.style.vertical = value;
        self
    }
    pub fn show_selected_icon(mut self, value: bool) -> Self {
        self.0.style.hide_check = !value;
        self
    }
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
            tabs: None,
            style: GroupStyle::default(),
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
pub struct Slider(ui::RangeControl, SliderAppearance);
type SliderTrack = Box<dyn FnOnce(f32, Option<f32>) -> AnyElement>;
type SliderThumb = Box<dyn Fn(Stateful<Div>) -> Stateful<Div>>;
#[derive(Default)]
struct SliderAppearance {
    ticks: usize,
    track: Option<SliderTrack>,
    thumb: Option<SliderThumb>,
    values: Vec<f64>,
    label: Option<Rc<dyn Fn(f64) -> SharedString>>,
}
impl Slider {
    pub fn on_change_start(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_drag_start(f);
        self
    }
    pub fn on_change_end(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_release(f);
        self
    }
    pub fn ticks(mut self, n: usize) -> Self {
        self.1.ticks = n;
        self
    }
    pub fn value_format(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.0 = self.0.value_format(f);
        self
    }
    pub fn value_labels(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.1.label = Some(Rc::new(f));
        self
    }
    pub fn track<E: IntoElement>(
        mut self,
        build: impl FnOnce(f32, Option<f32>) -> E + 'static,
    ) -> Self {
        self.1.track = Some(Box::new(move |a, b| build(a, b).into_any_element()));
        self
    }
    pub fn thumb(mut self, build: impl Fn(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.1.thumb = Some(Box::new(build));
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        range: ValueRange,
        value: f64,
        change: impl Fn(f64, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self(
            ui::RangeControl::new(id, label, range, value, move |v, _, w, cx| change(v, w, cx)),
            SliderAppearance {
                values: vec![value],
                ..Default::default()
            },
        )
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
        let index = std::cell::Cell::new(0);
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
                            if let Some(track) = self.1.track {
                                return track(start, end);
                            }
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
                                    let ticks = self.1.ticks;
                                    if ticks > 0 && ticks as f32 <= width / 4. {
                                        for i in 0..=ticks {
                                            let f = i as f32 / ticks as f32;
                                            let color = if (from..=to).contains(&f) {
                                                c.on_primary
                                            } else {
                                                c.primary
                                            };
                                            let x =
                                                b.left() + px(if rtl { 1. - f } else { f }) * width;
                                            w.paint_quad(
                                                fill(
                                                    Bounds::new(
                                                        point(x - px(1.5), b.center().y - px(1.5)),
                                                        size(px(3.), px(3.)),
                                                    ),
                                                    color,
                                                )
                                                .corner_radii(px(2.)),
                                            );
                                        }
                                    }
                                },
                            )
                            .w_full()
                            .h(px(16.))
                            .into_any_element()
                        },
                        move |el| {
                            let i = index.get();
                            index.set(i + 1);
                            if let Some(thumb) = &self.1.thumb {
                                return thumb(el);
                            }
                            el.when_some(self.1.label.as_ref(), |el, label| {
                                el.child(
                                    center()
                                        .absolute()
                                        .bottom(px(48.))
                                        .left(px(-24.))
                                        .min_w(px(52.))
                                        .px(px(8.))
                                        .rounded_full()
                                        .bg(c.inverse_surface)
                                        .text_color(c.inverse_on_surface)
                                        .type_style(t.typography.label_medium)
                                        .child(label(self.1.values[i])),
                                )
                            })
                            .w(px(4.))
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
    pub fn on_change_start(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_change_start(f);
        self
    }
    pub fn on_change_end(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_change_end(f);
        self
    }
    pub fn ticks(mut self, n: usize) -> Self {
        self.0 = self.0.ticks(n);
        self
    }
    pub fn value_format(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.0 = self.0.value_format(f);
        self
    }
    pub fn value_labels(mut self, f: impl Fn(f64) -> SharedString + 'static) -> Self {
        self.0 = self.0.value_labels(f);
        self
    }
    pub fn track<E: IntoElement>(
        mut self,
        build: impl FnOnce(f32, Option<f32>) -> E + 'static,
    ) -> Self {
        self.0 = self.0.track(build);
        self
    }
    pub fn thumb(mut self, build: impl Fn(Stateful<Div>) -> Stateful<Div> + 'static) -> Self {
        self.0 = self.0.thumb(build);
        self
    }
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
            SliderAppearance {
                values: vec![values.0, values.1],
                ..Default::default()
            },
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
    ExpandedRail,
    Drawer,
}
impl NavigationLayout {
    /// Space occupied by a default adaptive navigation column.
    pub fn sidebar_width(self, theme: &Theme) -> f32 {
        match self {
            Self::Bar => 0.,
            Self::Rail => NavigationRail::width(false),
            Self::ExpandedRail => NavigationRail::width(true),
            Self::Drawer => theme.drawers.width.unwrap_or(300.),
        }
    }
    pub fn for_width(width: maui::Pixels) -> Self {
        NavigationBreakpoints::default().layout(width)
    }
}
impl NavigationBar {
    pub(crate) fn adapt(self, layout: NavigationLayout) -> AnyElement {
        match layout {
            NavigationLayout::Bar => self.into_any_element(),
            NavigationLayout::Rail => NavigationRail(self.0).into_any_element(),
            NavigationLayout::ExpandedRail => {
                NavigationRail(self.0).expanded(true).into_any_element()
            }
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

    pub fn rail_width(mut self, width: f32) -> Self {
        self.0.style.width = Some(width.max(1.));
        self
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
    disabled: Rc<std::cell::RefCell<Vec<usize>>>,
    progress: ui::PageProgress,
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
            disabled: Default::default(),
            progress: Default::default(),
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
    /// None while every tab is disabled. The last index is retained for re-enabling.
    pub fn active_index(&self) -> Option<usize> {
        self.is_enabled(self.index()).then(|| self.index())
    }
    fn reconcile(&self, disabled: &[usize], w: &mut Window, cx: &mut App) {
        if self.disabled.borrow().as_slice() == disabled {
            return;
        }
        let previous = self.active_index();
        disabled.clone_into(&mut self.disabled.borrow_mut());
        let old = self.index();
        // Prefer the next tab on a tie, then the nearest earlier tab.
        let next = self.active_index().or_else(|| {
            (0..self.count)
                .filter(|i| self.is_enabled(*i))
                .min_by_key(|i| (i.abs_diff(old), *i < old))
        });
        if previous == next {
            return;
        }
        if let Some(index) = next {
            self.current.set(index);
        }
        // The associated page can appear before the strip in the element tree.
        // Refresh it even when all tabs became disabled or one was restored.
        let tabs = self.clone();
        w.defer(cx, move |w, cx| {
            if let Some(index) = next
                && tabs.active_index() == next
                && let Some(change) = &tabs.change
            {
                change(index, w, cx);
            }
            w.refresh();
        });
    }
    pub fn is_enabled(&self, index: usize) -> bool {
        index < self.count && !self.disabled.borrow().contains(&index)
    }
    pub fn on_progress(mut self, report: impl Fn(usize, f32, &mut App) + 'static) -> Self {
        self.progress = self.progress.on_progress(report);
        self
    }
    pub fn jump_to(&self, index: usize, w: &mut Window, cx: &mut App) {
        if self.is_enabled(index) {
            self.progress.jump();
            self.select(index, w, cx);
            w.refresh();
        }
    }
    pub fn position(&self) -> (usize, f32) {
        self.progress.position().unwrap_or((self.index(), 0.))
    }
    pub fn select(&self, index: usize, w: &mut Window, cx: &mut App) {
        if self.is_enabled(index) && self.current.replace(index) != index {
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
        let mut strip = Self::new(id, labels, tabs.index(), move |i, w, cx| {
            tabs.select(i, w, cx)
        });
        strip.0.tabs = Some(controller.clone());
        strip
    }
}
#[derive(maui::IntoElement)]
pub struct TabBarView(ui::PageView, TabController);
impl TabBarView {
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        controller: &TabController,
        build: impl FnMut(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        let tabs = controller.clone();
        let guard = tabs.clone();
        Self(
            ui::PageView::new(id, tabs.count, tabs.index(), build, move |i, w, cx| {
                tabs.select(i, w, cx)
            })
            .progress(&controller.progress)
            .can_select(move |i| guard.is_enabled(i)),
            controller.clone(),
        )
    }
}
impl RenderOnce for TabBarView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = Theme::current(w, cx).motion;
        match self.1.active_index() {
            Some(index) => self
                .0
                .index(index)
                .motion((!motion.reduced).then_some(motion.spatial))
                .into_any_element(),
            None => div().size_full().into_any_element(),
        }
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
            pub fn control_leading(mut self, value: bool) -> Self {
                self.toggle.leading = Some(value);
                self
            }
            pub fn error(mut self, value: bool) -> Self {
                self.toggle.error = value;
                self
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
