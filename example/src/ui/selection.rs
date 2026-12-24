use super::*;
use components::{change, edit, group, sample, wrap};

pub(super) struct Controls {
    checked: [bool; 2],
    filter: bool,
    input_chip: bool,
    date: Date,
    range: DateRange,
    time: Time,
    time_mode: usize,
    menu: usize,
    radio: usize,
    slider: f64,
    interval: (f64, f64),
    switches: [bool; 2],
    name: String,
    name_controller: TextController,
    email: String,
    city: String,
    notes: String,
}

impl Default for Controls {
    fn default() -> Self {
        let date = Date::new(2028, 2, 29).unwrap();
        Self {
            checked: [true, false],
            filter: true,
            input_chip: true,
            date,
            range: DateRange::new(date, Date::new(2028, 3, 5).unwrap()),
            time: Time::new(14, 30, 0, 0).unwrap(),
            time_mode: 0,
            menu: 0,
            radio: 0,
            slider: 40.,
            interval: (20., 75.),
            switches: [true, false],
            name: "Alex Morgan".into(),
            name_controller: TextController::default(),
            email: "alex".into(),
            city: String::new(),
            notes: String::new(),
        }
    }
}

impl Controls {
    fn checkboxes(&self, cx: &Context<Gallery>) -> Div {
        let all = self.checked == [true, true];
        let mixed = self.checked[0] != self.checked[1];
        column()
            .child(
                Checkbox::new(
                    "all",
                    "Select all",
                    all,
                    change(cx, |s, value| s.controls.checked = [value; 2]),
                )
                .when(mixed, Checkbox::indeterminate),
            )
            .child(
                column()
                    .pl(px(24.))
                    .children(
                        ["Photos", "Videos"]
                            .into_iter()
                            .enumerate()
                            .map(|(i, label)| {
                                Checkbox::new(
                                    ("checkbox", i),
                                    label,
                                    self.checked[i],
                                    change(cx, move |s, value| s.controls.checked[i] = value),
                                )
                            }),
                    )
                    .child(
                        Checkbox::new("disabled", "Documents", false, |_, _, _| {}).disabled(true),
                    ),
            )
    }

    fn chips(&self, cx: &Context<Gallery>) -> Div {
        wrap()
            .child(
                AssistChip::new("assist", "Assist")
                    .leading(Icon::Calendar)
                    .on_click(announce("Assist chip")),
            )
            .child(FilterChip::new(
                "filter",
                "Filter",
                self.filter,
                change(cx, |s, value| s.controls.filter = value),
            ))
            .when(self.input_chip, |el| {
                el.child(
                    InputChip::new("input", "Alex")
                        .avatar(Avatar::new("A").size(24.))
                        .on_remove(cx.listener(|s, _, _, cx| {
                            s.samples.controls.input_chip = false;
                            cx.notify()
                        })),
                )
            })
            .child(
                SuggestionChip::new(
                    "suggestion",
                    if self.input_chip {
                        "Suggestion"
                    } else {
                        "Restore Alex"
                    },
                )
                .elevated()
                .on_click(cx.listener(|s, _, w, cx| {
                    if s.samples.controls.input_chip {
                        notice("Suggestion chip", w, cx)
                    } else {
                        s.samples.controls.input_chip = true;
                        cx.notify()
                    }
                })),
            )
    }

    fn pickers(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let from = self.range.start().strftime("%b %-d");
        let until = self.range.end().map(|d| d.strftime("%b %-d").to_string());
        let range = until.map_or_else(|| from.to_string(), |to| format!("{from} – {to}"));
        let date = Button::new("date", self.date.strftime("%b %-d, %Y").to_string())
            .icon(Icon::Calendar)
            .on_click(cx.listener(|s, _, w, cx| {
                let result = DatePicker::show("Select date", s.samples.controls.date, w, cx);
                on_pick(cx, result, |s, date, _| s.samples.controls.date = date)
            }));
        let dates = Button::new("date-range", range)
            .style(ButtonStyle::Tonal)
            .on_click(cx.listener(|s, _, w, cx| {
                let result =
                    DateRangePicker::show("Select date range", s.samples.controls.range, w, cx);
                on_pick(cx, result, |s, range, _| s.samples.controls.range = range)
            }));
        let time = Button::new("time", self.time.strftime("%H:%M").to_string())
            .icon(Icon::Clock)
            .on_click(cx.listener(|s, _, w, cx| {
                let controls = &s.samples.controls;
                let mode = [
                    TimePickerMode::Scroll,
                    TimePickerMode::Input,
                    TimePickerMode::Dial,
                ][controls.time_mode];
                let result = TimePicker::show("Select time", controls.time, mode, w, cx);
                on_pick(cx, result, |s, time, _| s.samples.controls.time = time)
            }));
        group()
            .child(
                sample(t, "Date pickers", "DatePicker · DateRangePicker")
                    .child(wrap().child(date).child(dates)),
            )
            .child(
                sample(t, "Time picker", "TimePicker · TimePickerMode")
                    .child(
                        SegmentedButton::new(
                            "clock-mode",
                            ["Scroll", "Input", "Dial"],
                            self.time_mode,
                            change(cx, |s, i| s.controls.time_mode = i),
                        )
                        .label("Time input mode"),
                    )
                    .child(wrap().child(time)),
            )
    }

    pub(super) fn selection(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        group()
            .child(
                sample(t, "Checkboxes", "Checkbox · indeterminate")
                    .child(wrap().child(self.checkboxes(cx))),
            )
            .child(
                sample(
                    t,
                    "Chips",
                    "AssistChip · FilterChip · InputChip · SuggestionChip",
                )
                .child(self.chips(cx)),
            )
            .child(self.pickers(t, cx))
            .child(sample(t, "Menus", "DropdownMenu").child(DropdownMenu::new(
                "menu",
                "Sort by",
                ["Name", "Date modified", "Size", "Type"],
                Some(self.menu),
                change(cx, |s, i| s.controls.menu = i),
            )))
            .child(
                sample(t, "Radio buttons", "RadioGroup").child(
                    wrap().child(
                        RadioGroup::new(
                            "radio",
                            ["Option 1", "Option 2", "Option 3"],
                            self.radio,
                            change(cx, |s, i| s.controls.radio = i),
                        )
                        .disabled([2])
                        .label("Options"),
                    ),
                ),
            )
            .child(
                sample(t, "Sliders", "Slider · RangeSlider")
                    .child(
                        wrap()
                            .type_style(t.typography.label_large)
                            .child(format!("Value {:.0}", self.slider)),
                    )
                    .child(Slider::new(
                        "slider",
                        "Value",
                        ValueRange::new(0., 100.),
                        self.slider,
                        change(cx, |s, v| s.controls.slider = v),
                    ))
                    .child(wrap().type_style(t.typography.label_large).child(format!(
                        "Range {:.0} – {:.0}",
                        self.interval.0, self.interval.1
                    )))
                    .child(RangeSlider::new(
                        "range",
                        "Range",
                        ValueRange::new(0., 100.).step(5.),
                        self.interval,
                        change(cx, |s, v| s.controls.interval = v),
                    )),
            )
            .child(
                sample(t, "Switches", "Switch").child(
                    wrap()
                        .children(["Sound", "Vibration"].into_iter().enumerate().map(
                            |(i, label)| {
                                Switch::new(
                                    ("switch", i),
                                    label,
                                    self.switches[i],
                                    change(cx, move |s, v| s.controls.switches[i] = v),
                                )
                            },
                        ))
                        .child(
                            Switch::new("locked", "Disabled", true, |_, _, _| {}).disabled(true),
                        ),
                ),
            )
    }

    pub(super) fn text_inputs(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let valid = self
            .email
            .split_once('@')
            .is_some_and(|(name, domain)| !name.is_empty() && !domain.is_empty());
        group()
            .child(
                sample(t, "Text fields", "TextField · FieldStyle")
                    .child(
                        TextField::new(
                            "name",
                            self.name.clone(),
                            edit(cx, |s| &mut s.controls.name),
                        )
                        .label("Name")
                        .controller(&self.name_controller)
                        .autofill("name")
                        .style(FieldStyle::Filled)
                        .leading(Icon::Symbol(icons::ICON_ACCOUNT_CIRCLE))
                        .when(!self.name.is_empty(), |field| {
                            field.trailing(
                                IconButton::new("clear", "Clear name", Icon::Close).on_click({
                                    let name = self.name_controller.clone();
                                    move |_, w, cx| name.clear(w, cx)
                                }),
                            )
                        }),
                    )
                    .child(
                        TextField::new(
                            "email",
                            self.email.clone(),
                            edit(cx, |s| &mut s.controls.email),
                        )
                        .label("Email")
                        .autofill("email")
                        .formatter(|text| text.chars().filter(|c| !c.is_whitespace()).collect())
                        .leading(Icon::Symbol(icons::ICON_MAIL))
                        .when_else(
                            valid,
                            |f| f.helper("Contact email"),
                            |f| f.error("Use the format name@example.com"),
                        ),
                    )
                    .child(
                        TextField::new(
                            "notes",
                            self.notes.clone(),
                            edit(cx, |s| &mut s.controls.notes),
                        )
                        .label("Notes")
                        .max_length(120)
                        .lines(3)
                        .placeholder("Add a note")
                        .helper("Multiline input"),
                    )
                    .child(
                        TextField::new("disabled-input", "Disabled", |_, _| {})
                            .label("Status")
                            .disabled(true),
                    ),
            )
            .child(
                sample(t, "Autocomplete", "Autocomplete · Suggestions").child(
                    Autocomplete::new(
                        "city",
                        self.city.clone(),
                        [
                            "Amsterdam",
                            "Berlin",
                            "London",
                            "Paris",
                            "Shanghai",
                            "Tokyo",
                        ],
                        edit(cx, |s| &mut s.controls.city),
                    )
                    .label("City"),
                ),
            )
    }
}
