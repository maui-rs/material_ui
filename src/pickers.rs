use super::*;
use jiff::ToSpan;

fn picker_width(w: &Window) -> f32 {
    f32::from(
        w.inherited::<DialogBodyWidth>()
            .map_or_else(|| w.fully_visible_bounds().size.width, |b| b.0),
    )
}

// A calendar always needs seven columns. Keep the scaled line and hit
// height, fitting only the glyphs when the current font is too wide.
fn calendar_labels(
    w: &Window,
    mut style: TypeStyle,
    available: f32,
    labels: impl IntoIterator<Item = SharedString>,
) -> TypeStyle {
    let mut run = w.text_style().to_run(0);
    run.font.weight = style.weight;
    let widest = labels
        .into_iter()
        .map(|text| {
            run.len = text.len();
            let spacing = style.tracking * text.chars().count() as f32;
            let layout =
                w.text_system()
                    .layout_line(text, px(style.size), std::slice::from_ref(&run), None);
            f32::from(layout.width) + spacing
        })
        .fold(0_f32, f32::max);
    let scale = (available.max(1.) / widest.max(1.)).min(1.);
    style.size *= scale;
    style.tracking *= scale;
    style
}

#[derive(maui::IntoElement)]
struct ModeSelector(SegmentedButton);
impl RenderOnce for ModeSelector {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let type_size = Theme::current(w, cx).typography.label_large.size;
        self.0.vertical(picker_width(w) < 120. + type_size * 12.)
    }
}
pub use jiff::civil::{Date, Time};
use std::ops::RangeInclusive;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DateEntryMode {
    #[default]
    Calendar,
    Input,
}

#[derive(Clone, Default)]
pub struct DatePickerOptions {
    pub mode: DateEntryMode,
    pub bounds: Option<RangeInclusive<Date>>,
    pub monday_first: Option<bool>,
    pub selectable: Option<Rc<dyn Fn(Date) -> bool>>,
    /// An incomplete selection anchors the candidate end date.
    pub range_selectable: Option<Rc<dyn Fn(Date, DateRange) -> bool>>,
}
impl DatePickerOptions {
    fn allows(&self, d: Date) -> bool {
        self.bounds.as_ref().is_none_or(|r| r.contains(&d))
            && self.selectable.as_ref().is_none_or(|ok| ok(d))
    }
    fn valid_range(&self, r: DateRange) -> bool {
        self.allows(r.start)
            && r.end.is_some_and(|end| {
                self.allows(end)
                    && self
                        .range_selectable
                        .as_ref()
                        .is_none_or(|ok| ok(end, DateRange::starting(r.start)))
            })
    }
}

struct Month {
    shown: Date,
    cursor: Option<Date>,
    selected: Date,
    search: Option<maui::Task<()>>,
}

/// A month grid. Civil dates have no time zone and never cross a DST boundary.
#[derive(maui::IntoElement)]
pub struct DatePicker {
    id: ElementId,
    selected: Date,
    allowed: RangeInclusive<Date>,
    change: Change<Date>,
    monday: Option<bool>,
    predicate: Option<Rc<dyn Fn(Date) -> bool>>,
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
            monday: None,
            predicate: None,
            range: None,
        }
    }
    pub fn bounds(mut self, range: RangeInclusive<Date>) -> Self {
        assert!(!range.is_empty(), "date range must be ascending");
        self.allowed = range;
        self
    }
    pub fn selectable(mut self, f: impl Fn(Date) -> bool + 'static) -> Self {
        self.predicate = Some(Rc::new(f));
        self
    }
    pub fn show(
        title: impl Into<SharedString>,
        date: Date,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Presentation<Date> {
        Self::show_with(title, date, Default::default(), w, cx)
    }
    pub fn options(mut self, opt: DatePickerOptions) -> Self {
        if let Some(bounds) = opt.bounds {
            self = self.bounds(bounds);
        }
        self.monday = opt.monday_first;
        self.predicate = opt.selectable;
        self
    }
    pub fn show_with(
        title: impl Into<SharedString>,
        date: Date,
        options: DatePickerOptions,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Presentation<Date> {
        let validate = options.clone();
        if options.mode == DateEntryMode::Input {
            let strings = *MaterialStrings::current(w, cx);
            let handle = w.window_handle();
            return Dialog::pick_mapped(
                title,
                strings.format_date(date),
                w,
                cx,
                move |s| strings.parse_date(s).filter(|d| validate.allows(*d)),
                move |s, edit| {
                    let valid = strings.parse_date(&s).is_some_and(|d| options.allows(d));
                    let edit = Rc::new(edit);
                    TextField::new("date-text", s, move |s, cx| {
                        let edit = edit.clone();
                        cx.defer(move |cx| {
                            let _ = handle.update(cx, |_, w, cx| edit(s, w, cx));
                        })
                    })
                    .label(strings.enter_date)
                    .when(!valid, |f| f.error(strings.invalid_date))
                },
            );
        }
        Dialog::pick_if(
            title,
            date,
            w,
            cx,
            move |d| validate.allows(*d),
            move |d, edit| Self::new("date", d, edit).options(options.clone()),
        )
    }
    pub fn monday_first(mut self, enabled: bool) -> Self {
        self.monday = Some(enabled);
        self
    }
    fn day_navigation(
        &self,
        date: Date,
        rtl: bool,
        cursor: maui::Entity<Month>,
        active_focus: maui::FocusHandle,
    ) -> impl Fn(&maui::KeyDownEvent, &mut Window, &mut App) + 'static + use<> {
        let allowed = self.allowed.clone();
        let predicate = self.predicate.clone();
        let range = self.range.is_some();
        let change = self.change.clone();
        move |e, w, cx| {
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
            cursor.update(cx, |s, _| s.search = None);
            let Ok(start) = date.checked_add(delta) else {
                return;
            };
            let allowed = allowed.clone();
            let predicate = predicate.clone();
            let mut days = std::iter::successors(Some(start), move |day| {
                if start > date {
                    day.tomorrow().ok()
                } else {
                    day.yesterday().ok()
                }
            })
            .take_while(move |day| allowed.contains(day));
            let enabled = move |day: &Date| predicate.as_ref().is_none_or(|test| test(*day));
            let change = change.clone();
            let owner = cursor.downgrade();
            let focus = active_focus.clone();
            let commit = move |day: Date, w: &mut Window, cx: &mut App| {
                if !focus.is_focused(w) {
                    return;
                }
                if range {
                    let _ = owner.update(cx, |s, cx| {
                        s.shown = day.first_of_month();
                        s.cursor = Some(day);
                        cx.notify()
                    });
                } else {
                    change(day, w, cx)
                }
            };
            // Most moves are immediate. Longer exclusions are scanned
            // cooperatively so a new keystroke can cancel the search.
            for _ in 0..512 {
                let Some(day) = days.next() else { return };
                if enabled(&day) {
                    return commit(day, w, cx);
                }
            }
            let still_active = active_focus.clone();
            let task = w.spawn(cx, async move |cx| {
                for (i, day) in days.enumerate() {
                    if i % 2048 == 0 {
                        cx.background_executor()
                            .timer(std::time::Duration::from_millis(1))
                            .await;
                        if !cx
                            .update(|w, _| still_active.is_focused(w))
                            .unwrap_or(false)
                        {
                            return;
                        }
                    }
                    if enabled(&day) {
                        let _ = cx.update(|w, cx| commit(day, w, cx));
                        break;
                    }
                }
            });
            cursor.update(cx, |s, _| s.search = Some(task));
        }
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
            search: None,
        });
        let first = state.update(cx, |s, _| {
            if self.selected != s.selected {
                s.search = None;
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
                            s.search = None;
                            s.shown = target;
                            s.cursor = None;
                            cx.notify()
                        })
                    }
                })
        };
        let monday = self.monday.unwrap_or(strings.monday_first);
        let offset = if monday {
            first.weekday().to_monday_zero_offset()
        } else {
            first.weekday().to_sunday_zero_offset()
        };
        let names = strings.weekdays;
        let title = strings.month_title(first);
        let width = px(picker_width(w).min(360.));
        let stack_heading = f32::from(width) < 190. + t.typography.label_large.size * 9.;
        let years = i32::from(self.allowed.start().year())..=i32::from(self.allowed.end().year());
        let year_state = state.clone();
        let input_day = self.selected;
        let limits = self.allowed.clone();
        let predicate = self.predicate.clone();
        let set_day = self.change.clone();
        let edit_day = Button::new("enter-date", strings.enter_date)
            .style(ButtonStyle::Text)
            .size(ButtonSize::ExtraSmall)
            .icon(Icon::Edit)
            .on_click(move |_, w, cx| {
                let check = limits.clone();
                let test = predicate.clone();
                let valid = move |v: &String| {
                    strings
                        .parse_date(v)
                        .is_some_and(|d| check.contains(&d) && test.as_ref().is_none_or(|p| p(d)))
                };
                let validate = valid.clone();
                let handle = w.window_handle();
                let result = Dialog::pick_if(
                    strings.enter_date,
                    strings.format_date(input_day),
                    w,
                    cx,
                    valid,
                    move |value, change| {
                        let invalid = !validate(&value);
                        let change = Rc::new(change);

                        TextField::new("date-text", value, move |s, cx| {
                            let change = change.clone();
                            cx.defer(move |cx| {
                                let _ = handle.update(cx, |_, w, cx| change(s, w, cx));
                            })
                        })
                        .label(strings.enter_date)
                        .helper(strings.format_date(input_day))
                        .when(invalid, |f| f.error(strings.invalid_date))
                    },
                );
                let set_day = set_day.clone();
                w.spawn(cx, async move |cx| {
                    if let Some(v) = result.await
                        && let Some(d) = strings.parse_date(&v)
                    {
                        let _ = cx.update(|w, cx| set_day(d, w, cx));
                    }
                })
                .detach();
            });
        let heading = ui::pressable(
            "choose-year",
            Role::Button,
            strings.year,
            years.start() == years.end(),
            move |_, w, cx| {
                let years = years.clone();
                let result = Dialog::pick(
                    strings.year,
                    i32::from(first.year()),
                    w,
                    cx,
                    move |year, change| {
                        ScrollField::new("year", strings.year, years.clone(), year, change)
                    },
                );
                let state = year_state.clone();
                w.spawn(cx, async move |cx| {
                    if let Some(year) = result.await {
                        let _ = cx.update(|_, cx| {
                            state.update(cx, |s, cx| {
                                if let Ok(date) = Date::new(year as i16, first.month(), 1) {
                                    s.search = None;
                                    s.shown = date;
                                    s.cursor = None;
                                    cx.notify();
                                }
                            })
                        });
                    }
                })
                .detach();
            },
        )
        .type_style(t.typography.label_large)
        .font_weight(FontWeight::MEDIUM)
        .rounded(px(t.corners.small))
        .hover(move |s| s.bg(c.secondary_container))
        .py(px(6.))
        .child(title.clone());
        let navigation = row()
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
            ));
        let header = if stack_heading {
            column().w_full().child(center().child(heading)).child(
                navigation
                    .justify_between()
                    .child(month_button(
                        "next",
                        if rtl { Icon::Back } else { Icon::Next },
                        1,
                        strings.next_month,
                    ))
                    .child(month_button("next-year", Icon::Down, 12, strings.next_year)),
            )
        } else {
            navigation
                .child(center().flex_1().min_w_0().child(heading))
                .child(month_button(
                    "next",
                    if rtl { Icon::Back } else { Icon::Next },
                    1,
                    strings.next_month,
                ))
                .child(month_button("next-year", Icon::Down, 12, strings.next_year))
        };
        let cell_width = ((f32::from(width) - 16.) / 7.).floor();
        let weekday_style = calendar_labels(
            w,
            t.typography.body_small,
            cell_width - 2.,
            names.map(SharedString::from),
        );
        let mut panel = column()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(title)
            .w(width)
            .max_w_full()
            .p(px(8.))
            .rounded(px(t.corners.large))
            .bg(c.surface_container)
            .text_color(c.on_surface)
            .child(header)
            .child(row().w_full().children((0..7).map(|i| {
                center()
                    .flex_1()
                    .h(px(32_f32.max(t.typography.body_small.line_height + 8.)))
                    .text_color(c.on_surface_variant)
                    .type_style(weekday_style)
                    .child(names[(i + usize::from(monday)) % 7])
            })));
        // Keep one tab stop for the calendar, even when the selected day
        // is off screen. Reusing the handle also preserves focus across months.
        let enabled = |date: &Date| {
            self.allowed.contains(date) && self.predicate.as_ref().is_none_or(|test| test(*date))
        };
        let active_day = state
            .read(cx)
            .cursor
            .into_iter()
            .chain([self.selected])
            .find(|d| d.first_of_month() == first && enabled(d))
            .or_else(|| {
                (1..=first.days_in_month())
                    .filter_map(|d| Date::new(first.year(), first.month(), d).ok())
                    .find(enabled)
            });
        let active_focus = w
            .use_keyed_state((self.id.clone(), "active-day"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let day_height = t
            .pickers
            .day_height
            .unwrap_or(40.)
            .max(t.typography.label_large.line_height + 8.)
            .max(t.minimum_target());
        let days = first.days_in_month();
        let numbers = (1..=days)
            .map(|day| SharedString::from(day.to_string()))
            .collect::<Vec<_>>();
        let number_style = calendar_labels(
            w,
            t.typography.label_large,
            cell_width.min(day_height) - 4.,
            numbers.iter().cloned(),
        );

        let year = first.year();
        let month = first.month();
        for week in 0..(offset + days + 6) / 7 {
            let mut week_row = row().w_full();
            for weekday in 0..7 {
                let day = week * 7 + weekday + 1 - offset;
                let mut cell = center().flex_1().min_w_0().h(px(44_f32.max(day_height)));
                if (1..=days).contains(&day)
                    && let Ok(date) = Date::new(year, month, day)
                {
                    let disabled = !enabled(&date);
                    let active = date == self.selected
                        || self
                            .range
                            .is_some_and(|r| r.start == date || r.end == Some(date));
                    let inside = self.range.is_some_and(|r| r.contains(date)) && !disabled;
                    let (amount, highlight) = w.with_id(self.id.clone(), |w| {
                        w.with_id(date.to_string(), |w| {
                            let amount = t.motion.state("active-day", active, w, cx);
                            let highlight = if self.range.is_some() {
                                t.motion.state("range", inside, w, cx)
                            } else {
                                0.
                            };
                            (amount, highlight)
                        })
                    });
                    if highlight > 0. {
                        cell = cell.bg(c.secondary_container.opacity(highlight))
                    }
                    let bg = t.pickers.selected.unwrap_or(c.primary).opacity(amount);
                    let fg = mix_color(
                        c.on_surface,
                        t.pickers.foreground.unwrap_or(c.on_primary),
                        amount,
                    );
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
                    .when(Some(date) == active_day, |el| {
                        el.track_focus(&active_focus)
                            .on_key_down(self.day_navigation(
                                date,
                                rtl,
                                state.clone(),
                                active_focus.clone(),
                            ))
                    });
                    cell = cell.child(
                        target(el, fg, bg, disabled, t)
                            .aria_selected(active || inside)
                            .size(px(day_height))
                            .max_w_full()
                            .rounded_full()
                            .flex()
                            .items_center()
                            .justify_center()
                            .type_style(number_style)
                            .child(numbers[(day - 1) as usize].clone()),
                    );
                }
                week_row = week_row.child(cell);
            }
            panel = panel.child(week_row);
        }
        panel.child(center().child(edit_day))
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TimePickerMode {
    #[default]
    Scroll,
    Input,
    Dial,
}

#[derive(Clone, Copy, Debug)]
pub struct TimePickerOptions {
    pub mode: TimePickerMode,
    pub twelve_hour: Option<bool>,
    pub minute_step: u8,
    pub switch_modes: bool,
}
impl Default for TimePickerOptions {
    fn default() -> Self {
        Self {
            mode: TimePickerMode::Scroll,
            twelve_hour: None,
            minute_step: 1,
            switch_modes: true,
        }
    }
}
#[derive(Clone)]
struct TimeDraft {
    mode: TimePickerMode,
    time: Time,
    parts: [String; 2],
}
impl TimeDraft {
    fn new(mode: TimePickerMode, time: Time, twelve: bool) -> Self {
        let h = if twelve {
            (time.hour() + 11) % 12 + 1
        } else {
            time.hour()
        };
        Self {
            mode,
            time,
            parts: [format!("{h:02}"), format!("{:02}", time.minute())],
        }
    }
    fn parse(&self, twelve: bool, step: u8) -> Option<Time> {
        let mut h = self.parts[0].parse::<i8>().ok()?;
        let m = self.parts[1].parse::<i8>().ok()?;
        if twelve {
            if !(1..=12).contains(&h) {
                return None;
            }
            h = h % 12 + self.time.hour() / 12 * 12;
        }
        if !(0..60).contains(&m) || !(m as u8).is_multiple_of(step) {
            return None;
        }
        self.time.with().hour(h).minute(m).build().ok()
    }
}
fn minute_step(n: u8) -> u8 {
    assert!(
        (1..=60).contains(&n) && 60u8.is_multiple_of(n),
        "minute step must divide an hour"
    );
    n
}

/// Local civil time. Edits preserve seconds and subsecond precision.
#[derive(maui::IntoElement)]
pub struct TimePicker {
    id: ElementId,
    value: Time,
    change: Change<Time>,
    twelve_hour: Option<bool>,
    mode: TimePickerMode,
    step: u8,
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
            twelve_hour: None,
            mode: TimePickerMode::Scroll,
            step: 1,
        }
    }
    pub fn show(
        title: impl Into<SharedString>,
        time: Time,
        mode: TimePickerMode,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Presentation<Time> {
        Self::show_with(
            title,
            time,
            TimePickerOptions {
                mode,
                ..Default::default()
            },
            w,
            cx,
        )
    }
    pub fn minute_step(mut self, n: u8) -> Self {
        self.step = minute_step(n);
        self
    }
    pub fn show_with(
        title: impl Into<SharedString>,
        time: Time,
        opt: TimePickerOptions,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Presentation<Time> {
        let strings = *MaterialStrings::current(w, cx);
        let handle = w.window_handle();
        let twelve = opt.twelve_hour.unwrap_or(strings.twelve_hour);
        let step = minute_step(opt.minute_step);
        let modes = [
            TimePickerMode::Scroll,
            TimePickerMode::Input,
            TimePickerMode::Dial,
        ];
        let initial = TimeDraft::new(opt.mode, time, twelve);
        Dialog::pick_mapped(
            title,
            initial,
            w,
            cx,
            move |d| d.parse(twelve, step),
            move |draft, edit| {
                let edit = Rc::new(edit);
                let mode = draft.mode;
                let parsed = draft.parse(twelve, step);
                let mut panel = column().w_full().gap(px(12.));
                if opt.switch_modes {
                    let edit = edit.clone();
                    let time = parsed.unwrap_or(draft.time);
                    panel = panel.child(ModeSelector(SegmentedButton::new(
                        "mode",
                        strings.time_modes,
                        mode as usize,
                        move |i, w, cx| edit(TimeDraft::new(modes[i], time, twelve), w, cx),
                    )));
                }
                if mode != TimePickerMode::Input {
                    return panel.child(
                        Self::new("time", draft.time, move |t, w, cx| {
                            edit(TimeDraft::new(mode, t, twelve), w, cx)
                        })
                        .mode(mode)
                        .twelve_hour(twelve)
                        .minute_step(step),
                    );
                }
                for (i, label) in [strings.hour, strings.minute].into_iter().enumerate() {
                    let change = edit.clone();
                    let state = draft.clone();
                    let (min, max, spacing) = if i == 1 {
                        (0, 60 - step, step)
                    } else if twelve {
                        (1, 12, 1)
                    } else {
                        (0, 23, 1)
                    };
                    let valid = draft.parts[i]
                        .parse::<u8>()
                        .is_ok_and(|v| (min..=max).contains(&v) && v.is_multiple_of(spacing));
                    panel = panel.child(
                        TextField::new(("time-field", i), draft.parts[i].clone(), move |s, cx| {
                            let mut d = state.clone();
                            d.parts[i] = s;
                            let change = change.clone();
                            cx.defer(move |cx| {
                                let _ = handle.update(cx, |_, w, cx| change(d, w, cx));
                            })
                        })
                        .label(label)
                        .max_length(2)
                        .configuration(maui::TextInputConfiguration {
                            purpose: maui::TextInputPurpose::Number,
                            ..Default::default()
                        })
                        .when(!valid, |el| {
                            el.error(format!("{min:02}–{max:02} / {spacing}"))
                        }),
                    );
                }
                if twelve {
                    panel = panel.child(SegmentedButton::new(
                        "period",
                        strings.period,
                        usize::from(draft.time.hour() >= 12),
                        move |i, w, cx| {
                            let mut d = draft.clone();
                            d.time = d
                                .time
                                .with()
                                .hour(d.time.hour() % 12 + 12 * i as i8)
                                .build()
                                .unwrap();
                            edit(d, w, cx)
                        },
                    ));
                }
                panel
            },
        )
    }
    pub fn twelve_hour(mut self, enabled: bool) -> Self {
        self.twelve_hour = Some(enabled);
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
        let twelve = self.twelve_hour.unwrap_or(strings.twelve_hour);
        let h = if twelve {
            (time.hour() + 11) % 12 + 1
        } else {
            time.hour()
        };
        let (min, max) = if twelve { (1, 12) } else { (0, 23) };
        let step = i32::from(self.step);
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
        let available = picker_width(w).min(340.) - 32.;
        let stack = available < (t.typography.label_large.size * 12. + 74.);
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
            let hand = w.use_keyed_state((self.id.clone(), "minute-hand"), cx, |_, _| false);
            let minutes = *hand.read(cx);
            let header = hand.clone();
            panel = panel.child(
                SegmentedButton::new(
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
                )
                .vertical(stack),
            );
            let change = self.change.clone();
            let face = maui::container_query(move |size, w, cx| {
                let diameter = f32::from(size.width.min(size.height)).max(1.);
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
                // Morph between hands along the shorter arc, including across 12.
                // Direct pointer updates within the current hand stay one-to-one.
                let amount = t
                    .motion
                    .sample(
                        (self.id.clone(), "clock-hand"),
                        u8::from(minutes) as f32,
                        t.motion.spatial,
                        w,
                        cx,
                    )
                    .clamp(0., 1.);
                let hours = f32::from(h % 12) / 12.;
                let arc = (f32::from(time.minute()) / 60. - hours + 0.5).rem_euclid(1.) - 0.5;
                let angle = (hours + arc * amount) * std::f32::consts::TAU;
                let outer = radius - 24.;
                let hour_radius = if !twelve && h >= 12 {
                    radius * 0.49
                } else {
                    outer
                };
                let length = hour_radius + (outer - hour_radius) * amount;
                let tip = maui::point(px(angle.sin() * length), px(-angle.cos() * length));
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
                    let text_size = t.typography.label_large.size;
                    let spacing = ring(value) * std::f32::consts::TAU / 12.;
                    let sparse =
                        text_size * 1.5 > spacing || t.typography.label_large.line_height > 32.;
                    // Keep the full range accessible through the hand and numeric
                    // readout even when the inner ring only has room for ticks.
                    if (sparse && index % 3 != 0)
                        || (text_size * 1.5 > 32. && !minutes && !twelve && value >= 12)
                    {
                        face = face.child(
                            div()
                                .absolute()
                                .rounded_full()
                                .size(px(4.))
                                .bg(c.on_surface_variant)
                                .left(px(radius - 2.) + pt.x)
                                .top(px(radius - 2.) + pt.y),
                        );
                        continue;
                    }
                    let mut dial_style = t.typography.label_large;
                    if sparse {
                        dial_style.size = dial_style.size.min((radius * 0.18).clamp(12., 20.));
                        dial_style.line_height = dial_style.size * 1.4;
                    }
                    let el = center()
                        .absolute()
                        .size(px(32.))
                        .left(px(radius - 16.) + pt.x)
                        .top(px(radius - 16.) + pt.y)
                        .type_style(dial_style)
                        .when((pt - tip).magnitude() < 15., |el| {
                            el.text_color(c.on_primary)
                        })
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
                let scale = if minutes {
                    ValueRange::new(0., (60 - step).max(1).into())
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
                    scale.step(if minutes { step.into() } else { 1. }),
                    current.into(),
                    move |v, _, w, cx| {
                        if let Ok(next) =
                            updated(!minutes, if minutes && step == 60 { 0 } else { v as i8 })
                        {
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
                range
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
                    .flex_none()
            })
            .w_full()
            .max_w(px(280.))
            .h_auto()
            .aspect_ratio(1.)
            .flex_none();
            panel = panel.child(center().w_full().flex_none().child(face));
        } else {
            let part = |id: &'static str,
                        label: &'static str,
                        value: i8,
                        range: RangeInclusive<i32>,
                        hour: bool| {
                let change = self.change.clone();
                let unit = if hour { 1 } else { step };
                let field =
                    ScrollField::new(id, label, range, i32::from(value), move |n, w, cx| {
                        if let Ok(next) = updated(hour, n as i8) {
                            change(next, w, cx)
                        }
                    })
                    .looping(true)
                    .step(unit)
                    .format(|v| format!("{v:02}").into());
                if self.mode == TimePickerMode::Input {
                    field.input()
                } else {
                    field
                }
            };
            let hours = part("hour", strings.hour, h, min..=max, true);
            let minutes = part("minute", strings.minute, time.minute(), 0..=59, false);
            let fields = if stack {
                column()
                    .w_full()
                    .gap(px(12.))
                    .child(row().w_full().child(hours))
                    .child(row().w_full().child(minutes))
            } else {
                row()
                    .w_full()
                    .gap(px(4.))
                    .child(hours)
                    .child(div().type_style(t.emphasized.headline_medium).child(":"))
                    .child(minutes)
            };
            panel = panel.child(fields);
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
/// completes the interval. Choosing an earlier date starts a new interval.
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
        if self.end.is_some() || date < self.start {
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
    pub fn selectable(mut self, f: impl Fn(Date) -> bool + 'static) -> Self {
        self.0 = self.0.selectable(f);
        self
    }
    pub fn show(
        title: impl Into<SharedString>,
        range: DateRange,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Presentation<DateRange> {
        Self::show_with(title, range, Default::default(), w, cx)
    }
    pub fn range_selectable(mut self, f: impl Fn(Date, DateRange) -> bool + 'static) -> Self {
        let range = self.0.range.unwrap();
        let predicate = self.0.predicate.take();
        self.0.predicate = Some(Rc::new(move |d| {
            predicate.as_ref().is_none_or(|p| p(d)) && f(d, range)
        }));
        self
    }
    pub fn show_with(
        title: impl Into<SharedString>,
        range: DateRange,
        opt: DatePickerOptions,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Presentation<DateRange> {
        let validate = opt.clone();
        if opt.mode == DateEntryMode::Input {
            let s = *MaterialStrings::current(w, cx);
            let handle = w.window_handle();
            let fields = [
                s.format_date(range.start),
                range.end.map(|d| s.format_date(d)).unwrap_or_default(),
            ];
            let parse = move |v: &[String; 2]| {
                let start = s.parse_date(&v[0])?;
                let end = s.parse_date(&v[1])?;
                let range = DateRange::new(start, end);
                (start <= end && validate.valid_range(range)).then_some(range)
            };
            let check = parse.clone();
            return Dialog::pick_mapped(title, fields, w, cx, parse, move |v, edit| {
                let edit = Rc::new(edit);
                let invalid = check(&v).is_none();
                let field = |i: usize, label: &'static str| {
                    let edit = edit.clone();
                    let draft = v.clone();
                    let bad = !v[i].is_empty()
                        && (!s.parse_date(&v[i]).is_some_and(|d| opt.allows(d))
                            || (i == 1 && invalid));
                    TextField::new(("endpoint", i), v[i].clone(), move |value, cx| {
                        let edit = edit.clone();
                        let mut pair = draft.clone();
                        pair[i] = value;
                        cx.defer(move |cx| {
                            let _ = handle.update(cx, |_, w, cx| edit(pair, w, cx));
                        })
                    })
                    .label(label)
                    .when(bad, |el| el.error(s.invalid_date))
                };
                column()
                    .w_full()
                    .gap(px(12.))
                    .child(field(0, s.start_date))
                    .child(field(1, s.end_date))
            });
        }
        Dialog::pick_if(
            title,
            range,
            w,
            cx,
            move |r| validate.valid_range(*r),
            move |r, edit| {
                let mut picker = Self::new("range", r, edit);
                picker.0 = picker.0.options(opt.clone());
                if let Some(ok) = opt.range_selectable.clone() {
                    picker = picker.range_selectable(move |d, r| ok(d, r));
                }
                picker
            },
        )
    }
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

#[cfg(test)]
mod draft_tests {
    use super::*;
    #[test]
    fn earlier_day_restarts_range_and_constraints_apply_to_input() {
        let start = Date::new(2028, 2, 26).unwrap();
        let end = Date::new(2028, 2, 29).unwrap();
        assert_eq!(
            DateRange::starting(end).select(start),
            DateRange::starting(start)
        );
        let opt = DatePickerOptions {
            bounds: Some(start..=end),
            range_selectable: Some(Rc::new(|day, r| day > r.start())),
            ..Default::default()
        };
        assert!(opt.valid_range(DateRange::new(start, end)));
        assert!(!opt.valid_range(DateRange::new(end, end)));
        assert!(!opt.valid_range(DateRange::starting(start)));
    }
    #[test]
    fn rejects_invalid_minute_intervals_and_keeps_precision() {
        let time = Time::new(23, 45, 33, 100).unwrap();
        let mut d = TimeDraft::new(TimePickerMode::Input, time, true);
        assert_eq!(d.parse(true, 15), Some(time));
        d.parts[1] = "35".to_string();
        assert!(d.parse(true, 15).is_none());
        d.parts = ["12".into(), "30".into()];
        let new = d.parse(true, 15).unwrap();
        assert_eq!(new.hour(), 12);
        assert_eq!(new.second(), time.second());
        assert_eq!(new.subsec_nanosecond(), time.subsec_nanosecond());
        d.parts[0] = "0".to_string();
        assert!(d.parse(true, 15).is_none());
    }
}
