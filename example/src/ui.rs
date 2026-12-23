use material_ui::*;
use maui::{App, Context, Window, div, prelude::*, px};

pub(crate) struct Gallery {
    tab: usize,
    title: String,
    place: String,
    alerts: bool,
    reminder: usize,
    level: f64,
    priority: usize,
    day: Date,
    time: Time,
    confirm: bool,
    saved: bool,
    guests: Vec<&'static str>,
    delivery: usize,
    cover: Shape,
}
impl Default for Gallery {
    fn default() -> Self {
        Self {
            tab: 0,
            title: "Design review".into(),
            place: String::new(),
            alerts: true,
            reminder: 1,
            level: 60.,
            priority: 1,
            day: Date::new(2028, 2, 29).unwrap(),
            time: Time::new(14, 30, 0, 0).unwrap(),
            confirm: false,
            saved: false,
            guests: vec!["Emi", "Noah", "Ali"],
            delivery: 0,
            cover: Shape::Cookie7Sided,
        }
    }
}
fn pick_cover(current: Shape, w: &mut Window, cx: &mut App) -> maui::ui::Presentation<Shape> {
    Navigator::push("Cover shape", w, cx, move |reply, w, cx| {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let back = reply.clone();
        let colors = [
            (c.primary_container, c.on_primary_container),
            (c.tertiary_container, c.on_tertiary_container),
            (c.secondary_container, c.on_secondary_container),
            (c.primary, c.on_primary),
            (c.tertiary, c.on_tertiary),
        ];
        let grid = div()
            .w_full()
            .max_w(px(440.))
            .p(px(16.))
            .gap(px(8.))
            .flex()
            .flex_wrap()
            .justify_center()
            .children(Shape::ALL.iter().enumerate().map(|(i, &shape)| {
                let response = reply.clone();
                let selected = current == shape;
                let (base, foreground) = colors[(i + i / 5 * 2) % colors.len()];
                maui::ui::pressable(
                    ("shape", i),
                    maui::Role::Button,
                    format!("{shape:?}"),
                    false,
                    move |_, w, _| {
                        response.finish(shape, w);
                    },
                )
                .flex()
                .items_center()
                .justify_center()
                .size(px(64.))
                .rounded(px(t.corners.large))
                .aria_toggled(if selected {
                    maui::Toggled::True
                } else {
                    maui::Toggled::False
                })
                .bg(base)
                .border_2()
                .border_color(if selected {
                    c.on_surface
                } else {
                    maui::transparent_black()
                })
                .hover(|s| s.opacity(0.84))
                .focus_visible(|s| s.border_color(c.on_surface))
                .child(shape.draw(38., foreground))
            }));
        Scaffold::new()
            .app_bar(AppBar::new("Cover shape").size(AppBarSize::Medium).leading(
                IconButton::new("back", "Back", Icon::Back).on_click(move |_, w, _| {
                    back.dismiss(w);
                }),
            ))
            .child(
                ScrollView::new("covers").child(div().flex().w_full().justify_center().child(grid)),
            )
    })
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let weak = cx.weak_entity();
        let location = weak.clone();
        let dismiss = weak.clone();
        let body = div()
            .w_full()
            .max_w(px(720.))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(16.));
        let content = match self.tab {
            0 => body
                .child(
                    Card::new()
                        .child(
                            ListTile::new("organizer", "Studio calendar")
                                .subtitle("Shared with your team")
                                .leading(Avatar::new(Icon::Calendar)),
                        )
                        .child(Divider::new())
                        .child(
                            TextField::new("title", self.title.clone(), move |s, cx| {
                                let _ = weak.update(cx, |view, cx| {
                                    view.title = s;
                                    cx.notify()
                                });
                            })
                            .label("Event name")
                            .placeholder("Add a title"),
                        )
                        .child(
                            Autocomplete::new(
                                "city",
                                self.place.clone(),
                                [
                                    "Amsterdam",
                                    "Berlin",
                                    "London",
                                    "Paris",
                                    "Shanghai",
                                    "Tokyo",
                                ],
                                move |s, cx| {
                                    let _ = location.update(cx, |view, cx| {
                                        view.place = s;
                                        cx.notify()
                                    });
                                },
                            )
                            .label("Location"),
                        )
                        .child(SegmentedButton::new(
                            "priority",
                            ["Low", "Normal", "High"],
                            self.priority,
                            cx.processor(|view, i, _, cx| {
                                view.priority = i;
                                cx.notify()
                            }),
                        )),
                )
                .child(
                    Card::new()
                        .outlined()
                        .child(Switch::new(
                            "alerts",
                            "Reminders",
                            self.alerts,
                            cx.processor(|view, on, _, cx| {
                                view.alerts = on;
                                cx.notify()
                            }),
                        ))
                        .when(self.alerts, |el| {
                            el.child(DropdownMenu::new(
                                "reminder",
                                "Notify me",
                                [
                                    "At the start",
                                    "10 minutes before",
                                    "1 hour before",
                                    "1 day before",
                                ],
                                Some(self.reminder),
                                cx.processor(|view, i, _, cx| {
                                    view.reminder = i;
                                    cx.notify()
                                }),
                            ))
                            .child(div().child(format!("Volume   {}%", self.level)))
                            .child(Slider::new(
                                "volume",
                                "Volume",
                                ValueRange::new(0., 100.).step(5.),
                                self.level,
                                cx.processor(|view, v, _, cx| {
                                    view.level = v;
                                    cx.notify()
                                }),
                            ))
                        }),
                )
                .child(
                    div()
                        .flex()
                        .justify_end()
                        .gap(px(12.))
                        .child(
                            Button::new("reset", "Reset")
                                .style(ButtonStyle::Text)
                                .on_click(cx.listener(|view, _, _, cx| {
                                    *view = Self::default();
                                    cx.notify()
                                })),
                        )
                        .child(
                            Button::new("save", "Save")
                                .icon(Icon::Check)
                                .disabled(self.title.trim().is_empty())
                                .on_click(cx.listener(|view, _, _, cx| {
                                    view.confirm = true;
                                    cx.notify()
                                })),
                        ),
                ),
            2 => {
                let c = t.colors;
                let actions = || div().w_full().flex().flex_wrap().items_center().gap(px(8.));
                let mut delivery = ButtonGroup::new("delivery").label("Delivery").connected();
                for (i, name) in ["Email", "Calendar", "Link"].into_iter().enumerate() {
                    delivery = delivery.button(
                        Button::new(("method", i), name)
                            .selected(self.delivery == i)
                            .on_click(cx.listener(move |s, _, _, cx| {
                                s.delivery = i;
                                cx.notify()
                            })),
                    );
                }
                let people = self.guests.iter().enumerate().map(|(i, &name)| {
                    let (bg, fg) = [
                        (c.primary_container, c.on_primary_container),
                        (c.tertiary_container, c.on_tertiary_container),
                        (c.secondary_container, c.on_secondary_container),
                    ][i];
                    InputChip::new(("person", i), name)
                        .avatar(
                            div()
                                .size_full()
                                .rounded_full()
                                .bg(bg)
                                .text_color(fg)
                                .flex()
                                .items_center()
                                .justify_center()
                                .child(name[0..1].to_owned()),
                        )
                        .on_remove(cx.listener(move |s, _, _, cx| {
                            s.guests.retain(|n| *n != name);
                            cx.notify()
                        }))
                });
                let send = Button::new("send", "Send invites")
                    .icon(Icon::Next)
                    .disabled(self.guests.is_empty())
                    .on_click(|_, w, cx| {
                        Snackbar::new("sent", "Invites sent").show(w, cx).detach()
                    });
                let options = IconButton::new("schedule", "Schedule delivery", Icon::Down)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.tab = 1;
                        cx.notify()
                    }));
                body.gap(px(20.))
                    .child(
                        div()
                            .w_full()
                            .rounded(px(t.corners.extra_large))
                            .p(px(22.))
                            .flex()
                            .flex_col()
                            .gap(px(14.))
                            .bg(c.primary_container)
                            .text_color(c.on_primary_container)
                            .child(
                                actions()
                                    .justify_between()
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap(px(8.))
                                            .child(Icon::Calendar)
                                            .type_style(t.emphasized.title_medium)
                                            .child(self.day.strftime("%b %-d").to_string()),
                                    )
                                    .child(
                                        maui::ui::pressable(
                                            "pick-cover",
                                            maui::Role::Button,
                                            "Change cover shape",
                                            false,
                                            cx.listener(|s, _, w, cx| {
                                                let result = pick_cover(s.cover, w, cx);
                                                cx.spawn(async move |view, cx| {
                                                    if let Some(cover) = result.await {
                                                        let _ = view.update(cx, |s, cx| {
                                                            s.cover = cover;
                                                            cx.notify()
                                                        });
                                                    }
                                                })
                                                .detach();
                                            }),
                                        )
                                        .rounded_full()
                                        .border_2()
                                        .border_color(maui::transparent_black())
                                        .focus_visible(|style| style.border_color(c.primary))
                                        .child(self.cover.draw(64., c.primary)),
                                    ),
                            )
                            .child(
                                div()
                                    .type_style(t.emphasized.display_small)
                                    .child(self.title.clone()),
                            )
                            .child(div().type_style(t.typography.title_medium).child(format!(
                                "{}   ·   {}",
                                self.time.strftime("%H:%M"),
                                if self.place.is_empty() {
                                    "Studio"
                                } else {
                                    &self.place
                                }
                            ))),
                    )
                    .child(
                        actions()
                            .justify_between()
                            .child(div().type_style(t.emphasized.title_large).child("Guests"))
                            .child(
                                AssistChip::new("reset", "Restore")
                                    .leading(Icon::Add)
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.guests = vec!["Emi", "Noah", "Ali"];
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(actions().children(people))
                    .child(
                        ProgressIndicator::new(
                            "invited",
                            "Invitation list",
                            Some(self.guests.len() as f32 / 4.),
                        )
                        .wavy(),
                    )
                    .child(actions().child(delivery))
                    .child(
                        actions()
                            .child(FilterChip::new(
                                "remind",
                                "Reminders",
                                self.alerts,
                                cx.processor(|s, on, _, cx| {
                                    s.alerts = on;
                                    cx.notify()
                                }),
                            ))
                            .child(
                                SuggestionChip::new("timing", "Edit time")
                                    .leading(Icon::Clock)
                                    .on_click(cx.listener(|s, _, _, cx| {
                                        s.tab = 1;
                                        cx.notify()
                                    })),
                            ),
                    )
                    .child(
                        actions()
                            .justify_between()
                            .child(SplitButton::new("invite", send, options))
                            .child(
                                FabMenu::new("add", "Add to event", Icon::Add)
                                    .item(
                                        "Edit details",
                                        Icon::Edit,
                                        cx.listener(|s, _, _, cx| {
                                            s.tab = 0;
                                            cx.notify()
                                        }),
                                    )
                                    .item(
                                        "Set date",
                                        Icon::Calendar,
                                        cx.listener(|s, _, _, cx| {
                                            s.tab = 1;
                                            cx.notify()
                                        }),
                                    ),
                            ),
                    )
            }
            _ => body
                .items_center()
                .child(DatePicker::new(
                    "date",
                    self.day,
                    cx.processor(|view, date, _, cx| {
                        view.day = date;
                        cx.notify()
                    }),
                ))
                .child(TimePicker::new(
                    "time",
                    self.time,
                    cx.processor(|view, time, _, cx| {
                        view.time = time;
                        cx.notify()
                    }),
                )),
        };
        let mut page = Scaffold::new()
            .app_bar(AppBar::new("New event").child(Tooltip::new(
                "appearance",
                "Switch appearance",
                IconButton::new("mode", "Switch appearance", Icon::Star).on_click(
                    move |_, _, cx| {
                        if t.colors.surface.l > 0.5 {
                            Theme::dark().install(cx)
                        } else {
                            Theme::light().install(cx)
                        }
                    },
                ),
            )))
            .child(
                Tabs::new(
                    "page",
                    ["Details", "Schedule", "Invites"],
                    self.tab,
                    cx.processor(|view, i, _, cx| {
                        view.tab = i;
                        cx.notify()
                    }),
                )
                .icons([Icon::Edit, Icon::Clock, Icon::Add]),
            )
            .child(
                ScrollView::new("scroll")
                    .child(div().w_full().flex().justify_center().child(content)),
            );
        if self.confirm {
            page = page.child(
                Dialog::new("confirm", "Save event?", move |_, cx| {
                    let _ = dismiss.update(cx, |view, cx| {
                        view.confirm = false;
                        cx.notify()
                    });
                })
                .message(format!(
                    "{} · {} · {}",
                    self.title,
                    self.day,
                    self.time.strftime("%H:%M")
                ))
                .action(
                    Button::new("cancel", "Cancel")
                        .style(ButtonStyle::Text)
                        .on_click(cx.listener(|view, _, _, cx| {
                            view.confirm = false;
                            cx.notify()
                        })),
                )
                .action(
                    Button::new("done", "Save").on_click(cx.listener(|view, _, _, cx| {
                        view.confirm = false;
                        view.saved = true;
                        cx.notify()
                    })),
                ),
            );
        }
        if self.saved {
            let weak = cx.weak_entity();
            page = page.snackbar(Snackbar::new("saved", "Event saved").timeout(
                std::time::Duration::from_secs(4),
                move |_, cx| {
                    let _ = weak.update(cx, |view, cx| {
                        view.saved = false;
                        cx.notify()
                    });
                },
            ));
        }
        page
    }
}

#[cfg(all(
    test,
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod screenshots;
