use material_ui::*;
use maui::{Context, Modifiers, MouseButton, TestAppContext, Window, div, point, prelude::*, px};
use std::collections::BTreeSet;

// simulate_keystrokes sends only key down. Activation also requires a matching release.
fn activate(cx: &mut maui::VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    cx.simulate_event(maui::KeyUpEvent {
        keystroke: maui::Keystroke::parse(key).unwrap(),
    });
}

#[derive(Default)]
struct Panel {
    open: bool,
    hits: usize,
    confirmed: usize,
    selected: usize,
    query: String,
    number: f64,
}
impl Render for Panel {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let entity = cx.weak_entity();
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                Button::new("open", "Open").on_click(cx.listener(|s, _, _, cx| {
                    s.open = true;
                    cx.notify()
                })),
            )
            .child(
                Button::new("disabled", "Disabled")
                    .disabled(true)
                    .on_click(cx.listener(|s, _, _, _| s.hits += 100)),
            )
            .child(Switch::new("toggle", "Enabled", false, {
                let e = entity.clone();
                move |_, _, cx| {
                    let _ = e.update(cx, |s, cx| {
                        s.hits += 1;
                        cx.notify();
                    });
                }
            }))
            .child(
                Tabs::new("tabs", ["A", "B", "C"], self.selected, {
                    let e = entity.clone();
                    move |i, _, cx| {
                        let _ = e.update(cx, |s, cx| {
                            s.selected = i;
                            cx.notify();
                        });
                    }
                })
                .disabled([1]),
            )
            .child(
                TextField::new("query", self.query.clone(), {
                    let e = entity.clone();
                    move |text, cx| {
                        let _ = e.update(cx, |s, cx| {
                            s.query = text;
                            cx.notify();
                        });
                    }
                })
                .label("Name")
                .helper("Display name"),
            )
            .child(Slider::new(
                "level",
                "Level",
                ValueRange::new(0., 10.).step(1.),
                self.number,
                {
                    let e = entity.clone();
                    move |v, _, cx| {
                        let _ = e.update(cx, |s, cx| {
                            s.number = v;
                            cx.notify();
                        });
                    }
                },
            ))
            .when(self.open, |el| {
                el.child(
                    Dialog::new("dialog", "Confirm", move |_, cx| {
                        let _ = entity.update(cx, |s, cx| {
                            s.open = false;
                            cx.notify()
                        });
                    })
                    .message("Save changes?")
                    .action(
                        Button::new("approve", "Save").on_click(cx.listener(|s, _, _, cx| {
                            s.confirmed += 1;
                            cx.notify()
                        })),
                    ),
                )
            })
    }
}

#[maui::test]
fn tab_order_disabled_control_group_editor_and_keyboard_range(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Panel::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab tab");
    activate(cx, "space");
    cx.update(|_, cx| assert_eq!(root.read(cx).hits, 1));
    cx.simulate_keystrokes("tab right");
    cx.update(|_, cx| assert_eq!(root.read(cx).selected, 2));
    cx.simulate_keystrokes("tab");
    cx.simulate_input("每一帧🌱");
    cx.update(|_, cx| assert_eq!(root.read(cx).query, "每一帧🌱"));
    cx.simulate_keystrokes("tab right right");
    cx.update(|_, cx| assert_eq!(root.read(cx).number, 2.));
}

#[maui::test]
fn modal_traps_tab_and_restores_trigger_on_escape(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Panel::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab");
    let trigger = cx.update(|w, cx| w.focused(cx).unwrap());
    activate(cx, "enter");
    cx.run_until_parked();
    cx.update(|w, cx| {
        assert!(root.read(cx).open);
        assert!(!trigger.is_focused(w));
    });
    cx.simulate_keystrokes("tab tab shift-tab");
    activate(cx, "enter");
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).confirmed, 1);
        assert_eq!(root.read(cx).hits, 0)
    });
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    cx.update(|w, cx| {
        assert!(!root.read(cx).open);
        assert!(trigger.is_focused(w));
    });
}

#[maui::test]
fn disabled_target_never_activates_and_scrim_does_not_click_through(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Panel::default());
    cx.run_until_parked();
    let click = |y| point(px(20.), px(y));
    cx.simulate_click(click(58.), Modifiers::none());
    cx.simulate_click(click(18.), Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert!(root.read(cx).open));
    cx.simulate_click(click(102.), Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert!(!root.read(cx).open);
        assert_eq!(root.read(cx).hits, 0);
    });
}

struct Sliders((f64, f64));
impl Render for Sliders {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        div().w(px(228.)).child(RangeSlider::new(
            "price",
            "Price",
            ValueRange::new(0., 100.).step(5.),
            self.0,
            move |value, _, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.0 = value;
                    cx.notify()
                });
            },
        ))
    }
}
#[maui::test]
fn range_pointer_capture_clamps_and_never_crosses(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Sliders((10., 80.)));
    cx.run_until_parked();
    let at = |x| point(px(x), px(24.));
    cx.simulate_mouse_down(at(65.), MouseButton::Left, Modifiers::none());
    cx.update(|_, cx| assert_eq!(root.read(cx).0, (25., 80.)));
    cx.simulate_mouse_move(at(380.), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at(380.), MouseButton::Left, Modifiers::none());
    cx.update(|_, cx| assert_eq!(root.read(cx).0, (80., 80.)));
}

#[test]
fn selections_and_nonuniform_endpoints() {
    let r = ValueRange::new(1., 10.).step(4.);
    assert_eq!(r.normalize(9.75), 10.);
    assert_eq!(r.normalize(6.), 5.);
    assert_eq!(r.fraction(10.), 1.);
    let value = Selection::Multiple(BTreeSet::from([1, 3]));
    assert_eq!(
        value.choosing(3).choosing(4),
        Selection::Multiple(BTreeSet::from([1, 4]))
    );
    assert_eq!(
        Selection::Single(Some(1)).choosing(3),
        Selection::Single(Some(3))
    );
}
#[test]
fn palettes_keep_legible_foregrounds() {
    for scheme in [ColorScheme::light(), ColorScheme::dark()] {
        for accent in [maui::black(), maui::white(), maui::rgb(0xabcad0).into()] {
            let palette = scheme.with_accent(accent);
            assert!((palette.primary.l - palette.on_primary.l).abs() > 0.25);
        }
    }
}

#[maui::test]
fn touch_drags_the_selected_thumb_across_frames(cx: &mut TestAppContext) {
    use maui::{TouchEvent, TouchId, TouchPhase};
    let (root, cx) = cx.add_window_view(|_, _| Sliders((20., 70.)));
    cx.run_until_parked();
    for (phase, x) in [
        (TouchPhase::Started, 154.),
        (TouchPhase::Moved, 174.),
        (TouchPhase::Moved, 194.),
        (TouchPhase::Ended, 194.),
    ] {
        cx.simulate_event(TouchEvent {
            id: TouchId(5),
            phase,
            position: point(px(x), px(24.)),
            predicted_position: None,
            force: None,
            timestamp: None,
        });
    }
    cx.update(|_, cx| assert_eq!(root.read(cx).0, (20., 90.)));
}

#[derive(Default)]
struct Search {
    first: String,
    second: String,
}
impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let a = cx.weak_entity();
        let b = a.clone();
        div()
            .flex()
            .flex_col()
            .w(px(300.))
            .child(
                Autocomplete::new(
                    "first",
                    self.first.clone(),
                    ["Lima", "Lisbon", "Tokyo"],
                    move |s, cx| {
                        let _ = a.update(cx, |view, cx| {
                            view.first = s;
                            cx.notify();
                        });
                    },
                )
                .label("City"),
            )
            .child(SearchBar::new(
                "second",
                self.second.clone(),
                "Filter",
                move |s, cx| {
                    let _ = b.update(cx, |view, cx| {
                        view.second = s;
                        cx.notify();
                    });
                },
            ))
    }
}
#[maui::test]
fn autocomplete_commits_the_highlight_without_editing_its_sibling(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Search::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab");
    cx.simulate_input("li");
    cx.simulate_keystrokes("down enter");
    cx.update(|_, cx| assert_eq!(root.read(cx).first, "Lisbon"));
    cx.simulate_keystrokes("tab");
    cx.simulate_input("🗺️");
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).first, "Lisbon");
        assert_eq!(root.read(cx).second, "🗺️");
    });
}
#[maui::test]
fn suggestions_float_above_the_next_editor_and_accept_clicks(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Search::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab");
    cx.simulate_input("li");
    cx.simulate_click(point(px(68.), px(80.)), Modifiers::none());
    cx.update(|_, cx| assert_eq!(root.read(cx).first, "Lima"));
}

struct Calendar {
    date: Date,
    time: Time,
}
impl Render for Calendar {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let min = Date::new(2028, 2, 28).unwrap();
        let max = Date::new(2028, 2, 29).unwrap();
        div()
            .flex()
            .flex_col()
            .child(
                DatePicker::new(
                    "date",
                    self.date,
                    cx.processor(|s, value, _, cx| {
                        s.date = value;
                        cx.notify()
                    }),
                )
                .bounds(min..=max),
            )
            .child(
                TimePicker::new(
                    "clock",
                    self.time,
                    cx.processor(|s, value, _, cx| {
                        s.time = value;
                        cx.notify()
                    }),
                )
                .twelve_hour(true),
            )
    }
}
#[maui::test]
fn pickers_observe_bounds_leap_day_and_noon(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Calendar {
        date: Date::new(2028, 2, 28).unwrap(),
        time: Time::new(0, 15, 0, 0).unwrap(),
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("tab right right");
    cx.update(|_, cx| assert_eq!(root.read(cx).date.day(), 29));
    // The date editor comes before the hour and minute fields.
    cx.simulate_keystrokes("tab tab tab right tab right");
    cx.update(|_, cx| assert_eq!(root.read(cx).time, Time::new(12, 16, 0, 0).unwrap()));
}

#[derive(Default)]
struct Popups {
    sheet: bool,
    menu: bool,
    count: usize,
}
impl Render for Popups {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let sheet = cx.weak_entity();
        let menu = sheet.clone();
        div()
            .size_full()
            .child(
                Button::new("open", "Open").on_click(cx.listener(|s, _, _, cx| {
                    s.sheet = true;
                    cx.notify()
                })),
            )
            .when(self.sheet, |el| {
                el.child(
                    BottomSheet::new("sheet", "Commands", move |_, cx| {
                        let _ = sheet.update(cx, |s, cx| {
                            s.sheet = false;
                            cx.notify()
                        });
                    })
                    .child(Button::new("more", "More").on_click(cx.listener(
                        |s, _, _, cx| {
                            s.menu = true;
                            cx.notify()
                        },
                    ))),
                )
            })
            .when(self.menu, |el| {
                el.child(
                    Menu::new("menu", "Actions", point(px(20.), px(20.)), move |_, cx| {
                        let _ = menu.update(cx, |s, cx| {
                            s.menu = false;
                            cx.notify()
                        });
                    })
                    .disabled_item("Disabled")
                    .item(
                        "Run",
                        cx.listener(|s, _, _, cx| {
                            s.count += 1;
                            cx.notify()
                        }),
                    ),
                )
            })
    }
}
#[maui::test]
fn nested_overlays_restore_each_opener_and_accept_system_back(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Popups::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab");
    let opener = cx.update(|w, cx| w.focused(cx).unwrap());
    activate(cx, "enter");
    let more = cx.update(|w, cx| w.focused(cx).unwrap());
    activate(cx, "enter");
    cx.update(|_, cx| assert!(root.read(cx).menu));
    activate(cx, "enter");
    cx.update(|w, cx| {
        assert!(more.is_focused(w));
        assert_eq!(root.read(cx).count, 1)
    });
    for phase in [
        maui::BackGesturePhase::Started,
        maui::BackGesturePhase::Committed,
    ] {
        cx.simulate_event(maui::BackGestureEvent {
            phase,
            start_position: point(px(8.), px(8.)),
            progress: 1.,
        });
    }
    cx.update(|w, cx| {
        assert!(!root.read(cx).sheet);
        assert!(opener.is_focused(w))
    });
}

#[maui::test]
fn tapping_the_field_padding_or_label_focuses_the_editor(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Search::default());
    cx.run_until_parked();
    cx.simulate_click(point(px(3.), px(4.)), Modifiers::none());
    cx.simulate_input("Lima");
    cx.update(|_, cx| assert_eq!(root.read(cx).first, "Lima"));
    cx.simulate_keystrokes("escape tab");
    cx.simulate_click(point(px(28.), px(14.)), Modifiers::none());
    cx.simulate_input("!");
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).first, "Lima!");
        assert!(root.read(cx).second.is_empty());
    });
}

struct Notice {
    message: Option<usize>,
    closed: Vec<usize>,
}

impl Render for Notice {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let owner = cx.weak_entity();
        let mut page = Scaffold::new()
            .floating_action_button(div().size(px(56.)).debug_selector(|| "fab".into()));
        if let Some(id) = self.message {
            let notification = Snackbar::new(("notice", id), "Saved").timeout(
                std::time::Duration::from_secs(2),
                move |_, cx| {
                    let _ = owner.update(cx, |view, cx| {
                        view.closed.push(id);
                        view.message = None;
                        cx.notify();
                    });
                },
            );
            page = page.snackbar(
                div()
                    .w_full()
                    .min_h(px(96.))
                    .debug_selector(|| "message".into())
                    .child(notification),
            );
        }
        page
    }
}

#[maui::test]
fn replacing_a_snackbar_cancels_the_old_timeout(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Notice {
        message: Some(1),
        closed: vec![],
    });
    cx.run_until_parked();
    let tick = std::time::Duration::from_secs(1);
    cx.executor().advance_clock(tick);
    cx.update(|_, cx| {
        root.update(cx, |view, cx| {
            view.message = Some(2);
            cx.notify();
        })
    });
    cx.run_until_parked();
    cx.executor().advance_clock(tick);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).message, Some(2)));
    cx.executor().advance_clock(tick);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).closed, [2]));
}

#[cfg(debug_assertions)]
#[maui::test]
fn the_floating_action_clears_tall_notifications(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Notice {
        message: Some(1),
        closed: vec![],
    });
    cx.run_until_parked();
    let fab = cx.debug_bounds("fab").unwrap();
    let message = cx.debug_bounds("message").unwrap();
    assert!(fab.bottom() < message.top());
}

#[cfg(debug_assertions)]
#[maui::test]
fn keyboard_space_is_reserved_once_and_modal_content_stays_visible(cx: &mut TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Scaffold::new()
                .child(div().flex_1().debug_selector(|| "body".into()))
                .child(
                    BottomSheet::new("test", "Sheet", |_, _| {})
                        .child(div().h(px(52.)).debug_selector(|| "sheet-body".into())),
                )
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Page);
    let platform = cx.platform_window();
    platform.simulate_resize(maui::size(px(400.), px(800.)));
    platform.simulate_insets_change(maui::WindowInsets {
        safe_area: maui::Edges {
            top: px(30.),
            bottom: px(24.),
            ..Default::default()
        },
        ime: maui::Edges {
            bottom: px(330.),
            ..Default::default()
        },
        ..Default::default()
    });
    // Check final layout once the sheet has slid above the keyboard.
    cx.executor()
        .advance_clock(std::time::Duration::from_secs(1));
    cx.update(|w, cx| w.simulate_next_frame(cx));
    for auto in [true, false] {
        cx.update(|w, _| w.set_keyboard_avoidance(auto));
        cx.run_until_parked();
        let body = cx.debug_bounds("body").unwrap();
        assert_eq!((body.top(), body.bottom()), (px(30.), px(470.)));
        let sheet = cx.debug_bounds("sheet-body").unwrap();
        assert!(
            sheet.bottom() <= px(470.) && sheet.top() >= px(30.),
            "{sheet:?}"
        );
    }
}

struct LongList {
    handle: maui::UniformListScrollHandle,
    rows: std::rc::Rc<std::cell::RefCell<Vec<usize>>>,
}
impl Render for LongList {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let seen = self.rows.clone();
        div().w(px(300.)).h(px(240.)).child(
            ListView::new("long", 100_000, move |i, _, _| {
                seen.borrow_mut().push(i);
                div().h(px(40.)).child(format!("Row {i}"))
            })
            .track(&self.handle),
        )
    }
}

#[maui::test]
fn one_hundred_thousand_rows_only_build_the_visible_range(cx: &mut TestAppContext) {
    let handle = maui::UniformListScrollHandle::new();
    let rows = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let (root, cx) = cx.add_window_view(|_, _| LongList {
        handle: handle.clone(),
        rows: rows.clone(),
    });
    cx.run_until_parked();
    assert!(rows.borrow().contains(&0));
    assert!(rows.borrow().len() < 64);
    rows.borrow_mut().clear();
    handle.scroll_to_item(99_999, maui::ScrollStrategy::Bottom);
    cx.update(|_, cx| root.update(cx, |_, cx| cx.notify()));
    cx.run_until_parked();
    assert!(rows.borrow().contains(&99_999), "{rows:?}");
    assert!(rows.borrow().len() < 64);
    rows.borrow_mut().clear();
    cx.simulate_mouse_down(
        point(px(294.), px(228.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.simulate_mouse_move(
        point(px(294.), px(12.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.simulate_mouse_up(
        point(px(294.), px(12.)),
        MouseButton::Left,
        Modifiers::none(),
    );
    cx.run_until_parked();
    assert_eq!(handle.logical_scroll_top_index(), 0);
    assert!(rows.borrow().len() < 64);
}

#[maui::test]
fn screen_reader_sees_only_the_active_modal_and_recovers_after_dismissal(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Panel::default());
    cx.simulate_accessibility_activation();
    let labels = |cx: &mut maui::VisualTestContext| {
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            let tree = w.last_a11y_tree_update().unwrap();
            assert!(tree.nodes.iter().any(|(id, _)| *id == tree.focus));
            tree.nodes
                .iter()
                .filter_map(|(_, node)| node.label().or_else(|| node.value()).map(str::to_owned))
                .collect::<Vec<_>>()
        })
    };
    assert!(labels(cx).iter().any(|s| s == "Open"));
    cx.simulate_keystrokes("tab");
    activate(cx, "enter");
    cx.run_until_parked();
    let active = labels(cx);
    assert!(active.iter().any(|s| s == "Save"), "{active:?}");
    assert!(active.iter().any(|s| s == "Save changes?"), "{active:?}");
    assert!(
        !active.iter().any(|s| s == "Open" || s == "Name"),
        "{active:?}"
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(labels(cx).iter().any(|s| s == "Open"));
}

struct Choices {
    data: Suggestions,
    selection: Option<usize>,
    edits: usize,
}
impl Render for Choices {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(270.)).child(DropdownMenu::new(
            "country",
            "Country",
            self.data.clone(),
            self.selection,
            cx.processor(|view, i, _, cx| {
                view.selection = Some(i);
                view.edits += 1;
                cx.notify();
            }),
        ))
    }
}
#[maui::test]
fn dropdown_highlight_is_virtual_and_does_not_commit_on_escape(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Choices {
        data: Suggestions::new((0..100_000).map(|i| format!("Item {i}"))),
        selection: None,
        edits: 0,
    });
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    cx.simulate_keystrokes("tab down end");
    cx.run_until_parked();
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let tree = w.last_a11y_tree_update().unwrap();
        assert!(tree.nodes.len() < 64);
        let focused = tree.nodes.iter().find(|(id, _)| *id == tree.focus).unwrap();
        assert_eq!(focused.1.label(), Some("Item 99999"));
    });
    cx.simulate_keystrokes("escape");
    cx.update(|_, cx| assert_eq!(root.read(cx).selection, None));
    activate(cx, "enter");
    cx.simulate_keystrokes("pagedown down");
    activate(cx, "enter");
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).selection, Some(7));
        assert_eq!(root.read(cx).edits, 1);
    });
    cx.simulate_keystrokes("down home");
    for phase in [
        maui::BackGesturePhase::Started,
        maui::BackGesturePhase::Committed,
    ] {
        cx.simulate_event(maui::BackGestureEvent {
            phase,
            start_position: point(px(2.), px(2.)),
            progress: 1.,
        });
    }
    activate(cx, "enter");
    cx.update(|_, cx| assert_eq!(root.read(cx).edits, 1));
}

#[maui::test]
fn dropdown_click_outside_cancels_and_identical_labels_have_distinct_indices(
    cx: &mut TestAppContext,
) {
    let (root, cx) = cx.add_window_view(|_, _| Choices {
        data: ["Paris", "Paris", "Kyoto"].into(),
        selection: Some(0),
        edits: 0,
    });
    cx.run_until_parked();
    let click = |cx: &mut maui::VisualTestContext, x, y| {
        cx.simulate_click(point(px(x), px(y)), Modifiers::none())
    };
    click(cx, 45., 28.);
    click(cx, 390., 20.);
    click(cx, 48., 122.);
    cx.update(|_, cx| assert_eq!(root.read(cx).edits, 0));
    click(cx, 45., 28.);
    click(cx, 48., 122.);
    cx.update(|_, cx| assert_eq!(root.read(cx).selection, Some(1)));
}

struct ScrollableRange {
    scroll: maui::ScrollHandle,
    value: f64,
}
impl Render for ScrollableRange {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(228.)).h(px(200.)).child(
            ScrollView::new("form")
                .track(&self.scroll)
                .child(div().flex_none().h(px(72.)))
                .child(Slider::new(
                    "volume",
                    "Volume",
                    ValueRange::new(0., 100.).step(5.),
                    self.value,
                    cx.processor(|s, v, _, cx| {
                        s.value = v;
                        cx.notify()
                    }),
                ))
                .child(div().flex_none().h(px(600.))),
        )
    }
}
#[maui::test]
fn vertical_swipe_over_slider_scrolls_without_changing_its_value(cx: &mut TestAppContext) {
    use maui::{TouchEvent, TouchId, TouchPhase};
    let (root, cx) = cx.add_window_view(|_, _| ScrollableRange {
        scroll: maui::ScrollHandle::new(),
        value: 20.,
    });
    cx.run_until_parked();
    let touch = |x, y, phase| TouchEvent {
        id: TouchId(2),
        phase,
        position: point(px(x), px(y)),
        ..Default::default()
    };
    cx.simulate_event(touch(154., 96., TouchPhase::Started));
    cx.simulate_event(touch(154., 96., TouchPhase::Ended));
    cx.update(|_, cx| assert_eq!(root.read(cx).value, 70.));
    cx.simulate_event(touch(54., 96., TouchPhase::Started));
    cx.simulate_event(touch(56., 48., TouchPhase::Moved));
    cx.simulate_event(touch(57., 24., TouchPhase::Ended));
    cx.update(|_, cx| {
        let s = root.read(cx);
        assert_eq!(s.value, 70.);
        assert!(s.scroll.offset().y < px(0.));
    });
}

#[maui::test]
fn changing_direction_mirrors_the_layout_pointer_and_keyboard_together(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Page {
        value: f64,
    }
    impl Render for Page {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            Scaffold::new()
                .sidebar(div().w(px(80.)).debug_selector(|| "rail".into()))
                .child(Slider::new(
                    "level",
                    "Level",
                    ValueRange::new(0., 100.).step(5.),
                    self.value,
                    cx.processor(|s, v, _, cx| {
                        s.value = v;
                        cx.notify()
                    }),
                ))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Page::default());
    let platform = cx.platform_window();
    platform.simulate_resize(maui::size(px(308.), px(360.)));
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("rail").unwrap().left(), px(0.));
    let mut preferences = maui::SystemPreferences::from_locale(Some("ar".into()));
    preferences.reduce_motion = true;
    preferences.high_contrast = true;
    platform.simulate_preferences_change(preferences);
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("rail").unwrap().right(), px(308.));
    cx.simulate_click(point(px(64.), px(24.)), Modifiers::none());
    cx.update(|w, cx| {
        let theme = Theme::current(w, cx);
        assert!(theme.motion.is_disabled());
        assert_eq!(theme.colors.outline, theme.colors.on_surface);
        assert_eq!(root.read(cx).value, 75.);
    });
    cx.simulate_keystrokes("left");
    cx.update(|_, cx| assert_eq!(root.read(cx).value, 80.));
    platform.simulate_preferences_change(maui::SystemPreferences::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("left");
    cx.update(|_, cx| assert_eq!(root.read(cx).value, 75.));
}

#[maui::test]
fn popup_temporarily_claims_host_back_and_preserves_app_requests(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Choices {
        data: ["A", "B"].into(),
        selection: None,
        edits: 0,
    });
    let platform = cx.platform_window();
    platform.simulate_back_support(true);
    cx.run_until_parked();
    assert!(!platform.back_enabled());
    cx.simulate_keystrokes("tab down");
    cx.run_until_parked();
    assert!(platform.back_enabled());
    cx.simulate_event(maui::BackGestureEvent {
        phase: maui::BackGesturePhase::Committed,
        start_position: point(px(2.), px(2.)),
        progress: 1.,
    });
    cx.run_until_parked();
    assert!(!platform.back_enabled());
    cx.simulate_keystrokes("down");
    cx.update(|w, _| assert!(w.set_back_enabled(true)));
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(platform.back_enabled());
    cx.simulate_keystrokes("down");
    cx.update(|w, _| assert!(w.set_back_enabled(false)));
    assert!(platform.back_enabled());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(!platform.back_enabled());
}
