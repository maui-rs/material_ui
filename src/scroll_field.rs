use super::*;
use maui::{AccessibleAction, FocusHandle, TextInputConfiguration, TextInputPurpose};
use std::ops::RangeInclusive;

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScrollFieldSize {
    Small,
    #[default]
    Medium,
    Large,
}

struct Wheel {
    commit: Option<(i32, i32, i32, Change<i32>)>,
    focus: FocusHandle,
    draft: Option<String>,
    offset: f32,
    previous: i32,
    displacement: f32,
}

/// An integer wheel with bounded or cyclic stepping. Only the current
/// option and its neighbours are built, independent of the range length.
#[derive(maui::IntoElement)]
pub struct ScrollField {
    id: ElementId,
    label: SharedString,
    range: RangeInclusive<i32>,
    value: i32,
    change: Change<i32>,
    format: Rc<dyn Fn(i32) -> SharedString>,
    step: i32,
    cyclic: bool,
    input: bool,
    size: ScrollFieldSize,
    disabled: bool,
    editable: bool,
}
impl ScrollField {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        range: RangeInclusive<i32>,
        value: i32,
        change: impl Fn(i32, &mut Window, &mut App) + 'static,
    ) -> Self {
        assert!(!range.is_empty(), "ascending range required");
        Self {
            id: id.into(),
            label: label.into(),
            value: value.clamp(*range.start(), *range.end()),
            range,
            change: Rc::new(change),
            format: Rc::new(|n| n.to_string().into()),
            step: 1,
            cyclic: false,
            input: false,
            size: ScrollFieldSize::Medium,
            disabled: false,
            editable: true,
        }
    }
    /// Select from shared labels. No label copying, even for a long list.
    /// An empty list has no valid selection.
    pub fn from_options(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        labels: Rc<[SharedString]>,
        selected: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Option<Self> {
        let last = i32::try_from(labels.len().checked_sub(1)?).ok()?;
        Some(
            Self::new(
                id,
                label,
                0..=last,
                selected.min(last as usize) as i32,
                move |index, w, cx| change(index as usize, w, cx),
            )
            .format(move |i| labels[i as usize].clone())
            .editable(false),
        )
    }

    /// Space numeric options evenly from the lower bound.
    pub fn step(mut self, step: i32) -> Self {
        assert!(step > 0);
        self.step = step;
        self
    }
    pub fn looping(mut self, enabled: bool) -> Self {
        self.cyclic = enabled;
        self
    }
    pub fn size(mut self, size: ScrollFieldSize) -> Self {
        self.size = size;
        self
    }
    pub fn format(mut self, f: impl Fn(i32) -> SharedString + 'static) -> Self {
        self.format = Rc::new(f);
        self
    }
    pub fn input(mut self) -> Self {
        self.input = true;
        self
    }
    pub fn editable(mut self, value: bool) -> Self {
        self.editable = value;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    fn shifted(min: i32, max: i32, current: i32, steps: i64, cyclic: bool) -> Option<i32> {
        let (lo, hi) = (i64::from(min), i64::from(max));
        let n = i64::from(current) + steps;
        if cyclic {
            Some((lo + (n - lo).rem_euclid(hi - lo + 1)) as i32)
        } else {
            (lo..=hi).contains(&n).then_some(n as i32)
        }
    }
}
impl RenderOnce for ScrollField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(w, cx);
        let c = theme.colors;
        let id = self.id;
        let n = self.value;
        let input_mode = self.input && self.editable;
        let min = *self.range.start();
        let step = self.step;
        let units = move |v: i32| (i64::from(v) - i64::from(min)) / i64::from(step);
        let at = move |u: i64| (i64::from(min) + u * i64::from(step)) as i32;
        let max = at(units(*self.range.end()));
        let n = at(units(n));
        let cyclic = self.cyclic;
        let state = w.use_keyed_state((id.clone(), "wheel"), cx, |w, cx| {
            let focus = cx.focus_handle().tab_stop(true);
            cx.on_blur(&focus, w, |wheel: &mut Wheel, w, cx| {
                if let Some(text) = wheel.draft.take() {
                    cx.notify();
                    if let Some((min, max, step, change)) = wheel.commit.take()
                        && let Ok(value) = text.trim().parse::<i32>()
                        && (min..=max).contains(&value)
                        && (i64::from(value) - i64::from(min)) % i64::from(step) == 0
                        && value != wheel.previous
                    {
                        change(value, w, cx);
                    }
                }
            })
            .detach();
            Wheel {
                focus,
                commit: None,
                draft: None,
                offset: 0.,
                previous: n,
                displacement: 0.,
            }
        });
        state.update(cx, |s, _| {
            if self.disabled || !self.editable {
                s.draft = None;
            }
            s.commit =
                (!self.disabled && (self.editable)).then(|| (min, max, step, self.change.clone()));
            if input_mode || s.draft.is_some() {
                s.previous = n;
            }
        });
        let focus = state.read(cx).focus.clone();
        let draft = state.read(cx).draft.clone();
        let root = column()
            .id(id.clone())
            .min_w_0()
            .flex_1()
            .items_center()
            .gap(px(4.));
        let format = self.format;
        let change = self.change;
        if input_mode || draft.is_some() {
            let text = draft.unwrap_or_else(|| {
                let display = format(n);
                if display.parse::<i32>() == Ok(n) {
                    display.to_string()
                } else {
                    n.to_string()
                }
            });
            let commit = state.clone();
            let escape = state.clone();
            let handle = focus.clone();
            let edit = state.clone();
            let on_input = change.clone();
            let in_range = move |s: &str| {
                s.trim()
                    .parse::<i32>()
                    .ok()
                    .filter(|v| (min..=max).contains(v) && at(units(*v)) == *v)
            };
            let mut field = TextField::new("input", text.clone(), move |s, cx| {
                edit.update(cx, |s0, cx| {
                    s0.draft = Some(s);
                    cx.notify()
                });
            })
            .label(self.label)
            .disabled(self.disabled)
            .track_focus(&focus)
            .configuration(TextInputConfiguration {
                purpose: TextInputPurpose::Number,
                ..Default::default()
            })
            .on_submit(move |text, w, cx| {
                if let Some(v) = in_range(text) {
                    commit.update(cx, |s, cx| {
                        s.draft = None;
                        cx.notify()
                    });
                    on_input(v, w, cx);
                    handle.focus(w, cx);
                }
            });
            if in_range(&text).is_none() {
                field = field.error(format!("{min}–{max}"));
            }
            return root
                .capture_key_down(move |e, w, cx| {
                    if e.keystroke.key == "escape" {
                        escape.update(cx, |s, cx| {
                            s.draft = None;
                            cx.notify()
                        });
                        w.prevent_default();
                        cx.stop_propagation();
                    }
                })
                .child(field);
        }
        let h = [40., 52., 64.][self.size as usize];
        let text_style = match self.size {
            ScrollFieldSize::Small => theme.emphasized.title_large,
            ScrollFieldSize::Medium => theme.emphasized.headline_medium,
            ScrollFieldSize::Large => theme.emphasized.display_small,
        };
        let h = f32::max(h, text_style.line_height + 8.);
        let delta = state.update(cx, |s, _| {
            if s.previous != n {
                let d = i64::from(n) - i64::from(s.previous);
                let dir = if cyclic && 2 * d.abs() > i64::from(max) - i64::from(min) + 1 {
                    -d.signum()
                } else {
                    d.signum()
                };
                s.displacement += dir as f32;
                s.previous = n;
            }
            s.displacement
        });
        let y = theme
            .motion
            .sample((id, "offset"), delta, theme.motion.fast_spatial, w, cx);
        let shifted = move |amount| {
            if step == 1 {
                return Self::shifted(min, max, n, amount, cyclic);
            }
            let last = units(max);
            let index = units(n) + amount;
            if cyclic {
                Some(at(index.rem_euclid(last + 1)))
            } else {
                (0..=last).contains(&index).then(|| at(index))
            }
        };
        let mut field = column()
            .id("value")
            .control_style(true)
            .role(Role::SpinButton)
            .aria_label(self.label.clone())
            .aria_value(format(n))
            .aria_numeric_value(n as f64)
            .aria_min_numeric_value(min as f64)
            .aria_max_numeric_value(max as f64)
            .aria_disabled(self.disabled)
            .w_full()
            .h(px(h * 2. + 16.))
            .items_center()
            .justify_center()
            .overflow_hidden()
            .bg(c.surface_container_high)
            .rounded(px(theme.corners.large))
            .border_2()
            .border_color(maui::transparent_black())
            .focus_visible(move |s| s.border_color(c.primary));
        if !self.disabled {
            let editor = state.clone();
            let edit = Rc::new(move |w: &mut Window, cx: &mut App| {
                if self.editable {
                    editor.update(cx, |s, cx| {
                        s.draft = Some(n.to_string());
                        cx.notify()
                    });
                    w.request_virtual_keyboard();
                }
            });
            let activate = edit.clone();
            let input = focus.clone();
            let keys = change.clone();
            let wheel = change.clone();
            let setter = change.clone();
            field = field
                .track_focus(&focus)
                .tab_stop(true)
                .cursor_pointer()
                .on_click(move |_, w, cx| {
                    input.focus(w, cx);
                    activate(w, cx);
                })
                .on_key_down(move |e, w, cx| {
                    if e.keystroke.modifiers.modified() {
                        return;
                    }
                    let next = match e.keystroke.key.as_str() {
                        "enter" | "space" if self.editable => {
                            w.prevent_default();
                            cx.stop_propagation();
                            edit(w, cx);
                            return;
                        }
                        "up" | "right" => shifted(1),
                        "down" | "left" => shifted(-1),
                        "home" => Some(min),
                        "end" => Some(max),
                        _ => return,
                    };
                    w.prevent_default();
                    cx.stop_propagation();
                    if let Some(v) = next {
                        keys(v, w, cx)
                    }
                })
                .on_scroll(move |e, w, cx| {
                    let dy = f32::from(e.delta.pixel_delta(px(h)).y);
                    if dy == 0. {
                        return;
                    }
                    let steps = state.update(cx, |s, _| {
                        s.offset -= dy;
                        let steps = (s.offset / h).round().clamp(-10000., 10000.);
                        s.offset -= steps * h;
                        steps as i64
                    });
                    if steps != 0 {
                        let v = shifted(steps).unwrap_or(if steps > 0 { max } else { min });
                        if v != n {
                            wheel(v, w, cx)
                        }
                    }
                    cx.stop_propagation()
                })
                .on_a11y_action(AccessibleAction::SetValue, move |data, w, cx| {
                    if let Some(maui::accesskit::ActionData::NumericValue(v)) = data
                        && v.is_finite()
                    {
                        setter((v.round() as i32).clamp(min, max), w, cx)
                    }
                });
            for (action, d) in [
                (AccessibleAction::Increment, 1),
                (AccessibleAction::Decrement, -1),
            ] {
                if let Some(v) = shifted(d) {
                    let change = change.clone();
                    field = field.on_a11y_action(action, move |_, w, cx| change(v, w, cx));
                }
            }
        }
        let mut items = column()
            .w_full()
            .flex_none()
            .relative()
            .top(px((delta - y).clamp(-1., 1.) * h));
        for offset in -1..=1 {
            let v = shifted(offset);
            let el = center()
                .w_full()
                .h(px(h))
                .flex_none()
                .text_color(c.on_surface_variant)
                .type_style(theme.typography.title_medium)
                .when(offset == 0, |el| {
                    el.type_style(text_style)
                        .text_color(c.on_primary_container)
                        .bg(c.primary_container)
                        .rounded(px(theme.corners.medium))
                })
                .when_some(v, |el, v| el.child(format(v)));
            if let Some(value) = v
                && offset != 0
                && !self.disabled
                && value != n
            {
                let choose = change.clone();
                let focus = focus.clone();
                items = items.child(
                    el.id(if offset < 0 { "previous" } else { "next" })
                        .cursor_pointer()
                        .on_click(move |_, w, cx| {
                            cx.stop_propagation();
                            focus.focus(w, cx);
                            choose(value, w, cx);
                        }),
                );
            } else {
                items = items.child(el);
            }
        }
        root.child(
            div()
                .type_style(theme.typography.label_large)
                .child(self.label),
        )
        .child(
            field
                .when(self.disabled, |el| el.opacity(0.38))
                .child(items),
        )
    }
}
