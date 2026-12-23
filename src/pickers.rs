use super::*;
use jiff::ToSpan;
pub use jiff::civil::{Date, Time};
use std::ops::RangeInclusive;

struct Month {
    shown: Date,
    cursor: Option<Date>,
    selected: Date,
}

/// A month grid. Civil dates have no time zone and never cross a DST boundary.
#[derive(maui::IntoElement)]
pub struct DatePicker {
    id: ElementId,
    selected: Date,
    allowed: RangeInclusive<Date>,
    change: Change<Date>,
    monday: bool,
    range: Option<DateRange>,
}
impl DatePicker {
    pub fn new(
        id: impl Into<ElementId>,
        selected: Date,
        change: impl Fn(Date, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            selected,
            allowed: Date::MIN..=Date::MAX,
            change: Rc::new(change),
            monday: true,
            range: None,
        }
    }
    pub fn bounds(mut self, range: RangeInclusive<Date>) -> Self {
        assert!(!range.is_empty(), "date range must be ascending");
        self.allowed = range;
        self
    }
    pub fn monday_first(mut self, enabled: bool) -> Self {
        self.monday = enabled;
        self
    }
}
impl RenderOnce for DatePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let initial = self
            .selected
            .clamp(*self.allowed.start(), *self.allowed.end())
            .first_of_month();
        let state = w.use_keyed_state((self.id.clone(), "month"), cx, |_, _| Month {
            shown: initial,
            cursor: None,
            selected: self.selected,
        });
        let first = state.update(cx, |s, _| {
            if self.selected != s.selected {
                s.shown = initial;
                s.cursor = None;
                s.selected = self.selected
            }
            s.shown = s.shown.clamp(
                self.allowed.start().first_of_month(),
                self.allowed.end().first_of_month(),
            );
            s.shown
        });
        let strings = *MaterialStrings::current(w, cx);
        let rtl = w.system_preferences().right_to_left;
        let month_button = |id: &'static str, icon: Icon, delta: i32, label: &'static str| {
            let target = first.checked_add(delta.months()).ok().filter(|month| {
                month.last_of_month() >= *self.allowed.start() && *month <= *self.allowed.end()
            });
            let state = state.clone();
            IconButton::new(id, label, icon)
                .disabled(target.is_none())
                .on_click(move |_, _, cx| {
                    if let Some(target) = target {
                        state.update(cx, |s, cx| {
                            s.shown = target;
                            s.cursor = None;
                            cx.notify()
                        })
                    }
                })
        };
        let offset = if self.monday {
            first.weekday().to_monday_zero_offset()
        } else {
            first.weekday().to_sunday_zero_offset()
        };
        let names = strings.weekdays;
        let title = strings.month_title(first);
        let width = px(360.).min(w.viewport_size().width);
        let mut panel = column()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(title.clone())
            .w(width)
            .max_w_full()
            .p(px(8.))
            .rounded(px(t.corners.large))
            .bg(c.surface_container)
            .text_color(c.on_surface)
            .child(
                row()
                    .w_full()
                    .child(month_button(
                        "prev-year",
                        Icon::Up,
                        -12,
                        strings.previous_year,
                    ))
                    .child(month_button(
                        "prev",
                        if rtl { Icon::Next } else { Icon::Back },
                        -1,
                        strings.previous_month,
                    ))
                    .child(
                        center()
                            .flex_1()
                            .type_style(t.typography.label_large)
                            .font_weight(FontWeight::MEDIUM)
                            .child(title),
                    )
                    .child(month_button(
                        "next",
                        if rtl { Icon::Back } else { Icon::Next },
                        1,
                        strings.next_month,
                    ))
                    .child(month_button("next-year", Icon::Down, 12, strings.next_year)),
            )
            .child(row().w_full().children((0..7).map(|i| {
                center()
                    .flex_1()
                    .h(px(32.))
                    .text_color(c.on_surface_variant)
                    .type_style(t.typography.body_small)
                    .child(names[(i + usize::from(self.monday)) % 7])
            })));
        // Keep one tab stop for the calendar, even when the selected day
        // is off screen. Reusing the handle also preserves focus across months.
        let first_enabled = first.max(*self.allowed.start());
        let active_day =
            if self.allowed.contains(&self.selected) && self.selected.first_of_month() == first {
                self.selected
            } else {
                first_enabled
            };
        let active_focus = w
            .use_keyed_state((self.id.clone(), "active-day"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let active_day = state
            .read(cx)
            .cursor
            .filter(|d| d.first_of_month() == first && self.allowed.contains(d))
            .unwrap_or(active_day);
        let days = first.days_in_month();
        let year = first.year();
        let month = first.month();
        for week in 0..(offset + days + 6) / 7 {
            let mut week_row = row().w_full();
            for weekday in 0..7 {
                let day = week * 7 + weekday + 1 - offset;
                let mut cell = center().flex_1().min_w_0().h(px(44.));
                if (1..=days).contains(&day)
                    && let Ok(date) = Date::new(year, month, day)
                {
                    let disabled = !self.allowed.contains(&date);
                    let active = date == self.selected
                        || self
                            .range
                            .is_some_and(|r| r.start == date || r.end == Some(date));
                    let inside = self.range.is_some_and(|r| r.contains(date)) && !disabled;
                    if inside {
                        cell = cell.bg(c.secondary_container)
                    }
                    let (bg, fg) = if active {
                        (c.primary, c.on_primary)
                    } else {
                        (maui::transparent_black(), c.on_surface)
                    };
                    let change = self.change.clone();
                    let focus = active_focus.clone();
                    let month = self.range.map(|_| state.clone());
                    let el = ui::pressable(
                        date.to_string(),
                        Role::Button,
                        date.to_string(),
                        disabled,
                        move |_, w, cx| {
                            focus.focus(w, cx);
                            if let Some(month) = &month {
                                month.update(cx, |s, cx| {
                                    s.cursor = Some(date);
                                    cx.notify();
                                });
                            }
                            change(date, w, cx)
                        },
                    )
                    .tab_stop(false)
                    .when(date == active_day, |el| {
                        let allowed = self.allowed.clone();
                        let cursor = state.clone();
                        let range = self.range.is_some();
                        let change = self.change.clone();
                        el.track_focus(&active_focus).on_key_down(move |e, w, cx| {
                            if e.keystroke.modifiers.modified() {
                                return;
                            }
                            let delta = match e.keystroke.key.as_str() {
                                "left" if rtl => 1.days(),
                                "right" if rtl => (-1).days(),
                                "left" => (-1).days(),
                                "right" => 1.days(),
                                "up" => (-7).days(),
                                "down" => 7.days(),
                                "pageup" => (-1).months(),
                                "pagedown" => 1.months(),
                                _ => return,
                            };
                            cx.stop_propagation();
                            w.prevent_default();
                            if let Ok(day) = date.checked_add(delta)
                                && allowed.contains(&day)
                            {
                                if range {
                                    cursor.update(cx, |s, cx| {
                                        s.shown = day.first_of_month();
                                        s.cursor = Some(day);
                                        cx.notify()
                                    });
                                } else {
                                    change(day, w, cx)
                                }
                            }
                        })
                    });
                    cell = cell.child(
                        target(el, fg, bg, disabled, t)
                            .aria_selected(active || inside)
                            .size(px(40.))
                            .max_w_full()
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .type_style(t.typography.label_large)
                            .child(day.to_string()),
                    );
                }
                week_row = week_row.child(cell);
            }
            panel = panel.child(week_row);
        }
        panel
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimePickerMode {
    #[default]
    Scroll,
    Input,
    Dial,
}

/// Local civil time. Edits preserve seconds and subsecond precision.
#[derive(maui::IntoElement)]
pub struct TimePicker {
    id: ElementId,
    value: Time,
    change: Change<Time>,
    twelve_hour: bool,
    mode: TimePickerMode,
}
impl TimePicker {
    pub fn new(
        id: impl Into<ElementId>,
        value: Time,
        change: impl Fn(Time, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            value,
            change: Rc::new(change),
            twelve_hour: false,
            mode: TimePickerMode::Scroll,
        }
    }
    pub fn twelve_hour(mut self, enabled: bool) -> Self {
        self.twelve_hour = enabled;
        self
    }
    pub fn mode(mut self, mode: TimePickerMode) -> Self {
        self.mode = mode;
        self
    }
}
impl RenderOnce for TimePicker {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let strings = *MaterialStrings::current(w, cx);
        let time = self.value;
        let pm = time.hour() >= 12;
        let twelve = self.twelve_hour;
        let h = if twelve {
            (time.hour() + 11) % 12 + 1
        } else {
            time.hour()
        };
        let (min, max) = if twelve { (1, 12) } else { (0, 23) };
        let updated = move |hour: bool, n: i8| {
            if hour {
                time.with()
                    .hour(if twelve {
                        n % 12 + if pm { 12 } else { 0 }
                    } else {
                        n
                    })
                    .build()
            } else {
                time.with().minute(n).build()
            }
        };
        let mut panel = column()
            .id(self.id.clone())
            .w(px(340.))
            .max_w_full()
            .p(px(16.))
            .gap(px(12.))
            .rounded(px(t.corners.extra_large))
            .bg(c.surface_container_high)
            .text_color(c.on_surface);
        if self.mode == TimePickerMode::Dial {
            let hand = w.use_keyed_state((self.id, "minute-hand"), cx, |_, _| false);
            let minutes = *hand.read(cx);
            let header = hand.clone();
            panel = panel.child(SegmentedButton::new(
                "hand",
                [
                    format!("{} {h:02}", strings.hour),
                    format!("{} {:02}", strings.minute, time.minute()),
                ],
                usize::from(minutes),
                move |i, _, cx| {
                    header.update(cx, |s, cx| {
                        *s = i != 0;
                        cx.notify()
                    })
                },
            ));
            let diameter = (f32::from(w.viewport_size().width) - 48.).clamp(184., 280.);
            let radius = diameter * 0.5;
            let ring = |value: i8| {
                if !minutes && !twelve && value >= 12 {
                    radius * 0.49
                } else {
                    radius - 24.
                }
            };
            let point_at = |value: i8| {
                let angle =
                    f32::from(value) / if minutes { 60. } else { 12. } * std::f32::consts::TAU;
                maui::point(
                    px(angle.sin() * ring(value)),
                    px(-angle.cos() * ring(value)),
                )
            };
            let current = if minutes { time.minute() } else { h };
            let tip = point_at(current);
            let mut face = center()
                .size_full()
                .rounded_full()
                .relative()
                .bg(c.surface_container_highest)
                .child(
                    maui::canvas(
                        |_, _, _| (),
                        move |bounds, _, w, _| {
                            let mut path = maui::PathBuilder::stroke(px(2.));
                            path.move_to(bounds.center());
                            path.line_to(bounds.center() + tip);
                            if let Ok(path) = path.build() {
                                w.paint_path(path, c.primary);
                            }
                        },
                    )
                    .absolute()
                    .size_full(),
                )
                .child(div().size(px(6.)).rounded_full().bg(c.primary))
                .child(
                    div()
                        .absolute()
                        .size(px(36.))
                        .rounded_full()
                        .bg(c.primary)
                        .left(px(radius - 18.) + tip.x)
                        .top(px(radius - 18.) + tip.y),
                );
            let n = if minutes || twelve { 12 } else { 24 };
            for index in 0..n {
                let value = if minutes {
                    index * 5
                } else if twelve && index == 0 {
                    12
                } else {
                    index
                };
                let pt = point_at(value);
                let el = center()
                    .absolute()
                    .size(px(32.))
                    .left(px(radius - 16.) + pt.x)
                    .top(px(radius - 16.) + pt.y)
                    .type_style(t.typography.label_large)
                    .when(value == current, |el| el.text_color(c.on_primary))
                    .child(format!("{value:02}"));
                face = face.child(el);
            }
            if minutes && current % 5 != 0 {
                face = face.child(
                    div()
                        .absolute()
                        .size(px(6.))
                        .rounded_full()
                        .bg(c.on_primary)
                        .left(px(radius - 3.) + tip.x)
                        .top(px(radius - 3.) + tip.y),
                );
            }
            let change = self.change.clone();
            let scale = if minutes {
                ValueRange::new(0., 59.)
            } else {
                ValueRange::new(min.into(), max.into())
            };
            let mut range = ui::RangeControl::new(
                "dial",
                if minutes {
                    strings.minute
                } else {
                    strings.hour
                },
                scale.step(1.),
                current.into(),
                move |v, _, w, cx| {
                    if let Ok(next) = updated(!minutes, v as i8) {
                        change(next, w, cx);
                    }
                },
            )
            .value_at(move |b, p| {
                let d = p - b.center();
                let (x, y) = (f32::from(d.x), f32::from(d.y));
                if x.hypot(y) < 6. {
                    return f64::from(current);
                }
                let angle = x.atan2(-y) / std::f32::consts::TAU;
                let ticks = if minutes { 60 } else { 12 };
                let value = (angle * ticks as f32).round() as i32;
                let value = value.rem_euclid(ticks);
                if minutes {
                    value.into()
                } else if twelve {
                    if value == 0 { 12. } else { value.into() }
                } else if x.hypot(y) < radius * 0.745 - 12. {
                    f64::from(value + 12)
                } else {
                    value.into()
                }
            });
            if !minutes {
                range = range.on_release(move |_, cx| {
                    hand.update(cx, |s, cx| {
                        *s = true;
                        cx.notify()
                    })
                });
            }
            let dial = range
                .render_with(
                    w,
                    cx,
                    |_, _| face.into_any_element(),
                    |el| {
                        el.size_full()
                            .left_0()
                            .rounded_full()
                            .focus_visible(move |s| s.border_2().border_color(c.primary))
                    },
                )
                .size(px(diameter))
                .flex_none();
            panel = panel.child(center().child(dial));
        } else {
            let part = |id: &'static str,
                        label: &'static str,
                        value: i8,
                        range: RangeInclusive<i32>,
                        hour: bool| {
                let change = self.change.clone();
                let field = ScrollField::new(id, label, range, value.into(), move |n, w, cx| {
                    if let Ok(next) = updated(hour, n as i8) {
                        change(next, w, cx)
                    }
                })
                .looping(true)
                .format(|v| format!("{v:02}").into());
                if self.mode == TimePickerMode::Input {
                    field.input()
                } else {
                    field
                }
            };
            panel = panel.child(
                row()
                    .w_full()
                    .gap(px(4.))
                    .child(part("hour", strings.hour, h, min..=max, true))
                    .child(div().type_style(t.emphasized.headline_medium).child(":"))
                    .child(part("minute", strings.minute, time.minute(), 0..=59, false)),
            );
        }
        if twelve {
            panel = panel.child(SegmentedButton::new(
                "period",
                strings.period,
                usize::from(pm),
                move |i, w, cx| {
                    if let Ok(next) = time.with().hour(time.hour() % 12 + i as i8 * 12).build() {
                        (self.change)(next, w, cx)
                    }
                },
            ));
        }
        panel
    }
}

/// A civil date interval. The first activation sets an anchor and the next
/// completes an inclusive interval in either direction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DateRange {
    start: Date,
    end: Option<Date>,
}
impl DateRange {
    pub fn starting(start: Date) -> Self {
        Self { start, end: None }
    }
    pub fn new(a: Date, b: Date) -> Self {
        Self {
            start: a.min(b),
            end: Some(a.max(b)),
        }
    }
    pub fn start(self) -> Date {
        self.start
    }
    pub fn end(self) -> Option<Date> {
        self.end
    }
    pub fn contains(self, date: Date) -> bool {
        (self.start..=self.end.unwrap_or(self.start)).contains(&date)
    }
    pub fn select(self, date: Date) -> Self {
        if self.end.is_some() {
            Self::starting(date)
        } else {
            Self::new(self.start, date)
        }
    }
}

/// A range calendar sharing the DatePicker grid. Arrow keys move focus without
/// committing an endpoint. Press Enter or Space to select the focused day.
#[derive(maui::IntoElement)]
pub struct DateRangePicker(DatePicker);
impl DateRangePicker {
    pub fn new(
        id: impl Into<ElementId>,
        range: DateRange,
        change: impl Fn(DateRange, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut picker = DatePicker::new(id, range.end.unwrap_or(range.start), move |d, w, cx| {
            change(range.select(d), w, cx)
        });
        picker.range = Some(range);
        Self(picker)
    }
    pub fn bounds(mut self, range: RangeInclusive<Date>) -> Self {
        self.0 = self.0.bounds(range);
        self
    }
    pub fn monday_first(mut self, value: bool) -> Self {
        self.0 = self.0.monday_first(value);
        self
    }
}
impl RenderOnce for DateRangePicker {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
