use material_ui::*;
use maui::{
    Context, TestAppContext, TouchPhase, VisualTestContext, Window, div, point, prelude::*, px,
};
use std::{cell::Cell, rc::Rc, time::Duration};

fn touch(cx: &mut VisualTestContext, phase: TouchPhase, x: f32, y: f32) {
    cx.simulate_event(maui::TouchEvent {
        id: maui::TouchId(1),
        phase,
        position: point(px(x), px(y)),
        ..Default::default()
    });
    cx.run_until_parked();
}
fn has(cx: &mut VisualTestContext, label: &str) -> bool {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .any(|(_, n)| n.label() == Some(label))
    })
}

#[maui::test]
fn controller_formats_paste_and_counts_combined_characters(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Editor {
        controller: TextController,
        text: String,
    }
    impl Render for Editor {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            TextField::new("field", self.text.clone(), move |v, cx| {
                let _ = owner.update(cx, |s, cx| {
                    s.text = v;
                    cx.notify()
                });
            })
            .controller(&self.controller)
            .max_length(3)
            .formatter(|s| s.replace('!', ""))
            .autofill("name")
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Editor::default());
    cx.run_until_parked();
    let controller = cx.update(|_, cx| root.read(cx).controller.clone());
    cx.update(|w, cx| controller.set_text("A!👨‍👦BC", w, cx));
    cx.run_until_parked();
    cx.update(|w, cx| {
        assert_eq!(&root.read(cx).text, "A👨‍👦B");
        controller.select(1..6, w, cx);
        assert_eq!(controller.selection(cx), Some(1..6));
        controller.clear(w, cx);
        assert_eq!(&root.read(cx).text, "");
    });
}

#[maui::test]
fn typed_form_keeps_values_on_validation_then_resets(cx: &mut TestAppContext) {
    let saved = Rc::new(Cell::new(None));
    let output = saved.clone();
    let start = Date::new(2028, 2, 29).unwrap();
    let (form, cx) = cx.add_window_view(move |_, cx| {
        let state = cx.new(|_| {
            FormState::new([
                FormField::typed("date", "Date", start, |b| {
                    DatePicker::new("date", b.value, b.change)
                })
                .into(),
                FormField::typed("ready", "Ready", false, |b| {
                    SwitchListTile::new("ready", b.label, b.value, b.change).track_focus(&b.focus)
                })
                .validate(|checked, values| {
                    (!checked && values.get::<Date>("date").is_some()).then(|| "Required".into())
                })
                .into(),
            ])
            .on_submit(move |values, _, _| output.set(values.get::<Date>("date").copied()))
        });
        Fields(state)
    });
    struct Fields(maui::Entity<FormState>);
    impl Render for Fields {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Form::new("test", &self.0)
        }
    }
    cx.run_until_parked();
    cx.update(|w, cx| {
        let form = form.read(cx).0.clone();
        assert!(!FormState::submit(&form, w, cx));
        assert_eq!(form.read(cx).error("ready"), Some("Required"));
        form.update(cx, |s, cx| assert!(!s.set("ready", "true".into(), cx)));
        form.update(cx, |s, cx| assert!(s.set_value("ready", true, cx)));
        assert!(form.read(cx).is_dirty());
        assert!(FormState::submit(&form, w, cx));
        assert_eq!(saved.get(), Some(start));
        form.update(cx, |s, cx| s.reset(cx));
        assert_eq!(form.read(cx).values().get::<bool>("ready"), Some(&false));
        assert!(!form.read(cx).is_dirty());
    });
}

#[maui::test]
fn disabled_duplicate_label_does_not_steal_the_selected_value(cx: &mut TestAppContext) {
    struct Options(u32);
    impl Render for Options {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            DropdownMenu::entries(
                "cities",
                "City",
                [
                    MenuEntry::new(7, "Paris").disabled(true),
                    MenuEntry::new(18, "Paris").icon(Icon::Home),
                    MenuEntry::new(21, "Lima"),
                ],
                None,
                cx.processor(|s, i, _, cx| {
                    s.0 = i;
                    cx.notify()
                }),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Options(0));
    cx.run_until_parked();
    cx.simulate_keystrokes("tab down enter");
    cx.simulate_event(maui::KeyUpEvent {
        keystroke: maui::Keystroke::parse("enter").unwrap(),
    });
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 18));
}

#[maui::test]
fn debounced_autocomplete_returns_the_typed_value_of_the_latest_result(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Search {
        q: String,
        selected: usize,
    }
    impl Render for Search {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            div().w(px(320.)).child(
                Autocomplete::remote(
                    "query",
                    self.q.clone(),
                    |q| async move {
                        vec![MenuEntry::new(q.len(), format!("Result {q}")).content(|| "Custom")]
                    },
                    move |v, cx| {
                        let _ = owner.update(cx, |s, cx| {
                            s.q = v;
                            cx.notify()
                        });
                    },
                    cx.processor(|s, i, _, cx| {
                        s.selected = i;
                        cx.notify()
                    }),
                )
                .debounce(Duration::from_millis(40)),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Search::default());
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab");
    cx.simulate_input("a");
    cx.executor().advance_clock(Duration::from_millis(20));
    cx.simulate_input("b");
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(25));
    cx.run_until_parked();
    assert!(!has(cx, "Result a"));
    cx.executor().advance_clock(Duration::from_millis(30));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).q, "ab"));
    assert!(has(cx, "Result ab"));
    cx.simulate_keystrokes("enter");
    cx.update(|_, cx| assert_eq!(root.read(cx).selected, 2));
}

#[maui::test]
fn menus_skip_disabled_commands_navigate_and_return_to_anchor(cx: &mut TestAppContext) {
    struct File(usize);
    impl Render for File {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let action = cx.processor(|s, (), _, cx| {
                s.0 += 1;
                cx.notify()
            });
            MenuBar::new("bar").child(
                MenuAnchor::new("file", "File")
                    .item(MenuItem::new("Print", |_, _| panic!("disabled")).disabled(true))
                    .item(SubmenuButton::new(
                        "Export",
                        [MenuItem::new("PNG", move |w, cx| action((), w, cx)).shortcut("ctrl-p")],
                    )),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| File(0));
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab down right");
    assert!(has(cx, "PNG"));
    cx.simulate_keystrokes("escape");
    assert!(has(cx, "Print"));
    cx.simulate_keystrokes("right ctrl-p");
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 1));
    assert!(!has(cx, "PNG"));
    cx.simulate_keystrokes("down right enter");
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 2));
}

#[maui::test]
fn swiping_the_page_view_and_using_the_tab_strip_share_selection(cx: &mut TestAppContext) {
    struct View(TabController);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(320.))
                .child(Tabs::controlled("strip", ["One", "Two", "Three"], &self.0))
                .child(div().w_full().h(px(200.)).child(TabBarView::new(
                    "content",
                    &self.0,
                    |i, _, _| i.to_string(),
                )))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View(TabController::new(3, 0)));
    cx.run_until_parked();
    touch(cx, TouchPhase::Started, 250., 120.);
    touch(cx, TouchPhase::Moved, 120., 120.);
    touch(cx, TouchPhase::Ended, 100., 120.);
    cx.update(|_, cx| assert_eq!(root.read(cx).0.index(), 1));
    cx.simulate_keystrokes("tab right");
    cx.update(|_, cx| assert_eq!(root.read(cx).0.index(), 2));
}

#[maui::test]
fn reorder_reports_final_index_and_ignores_cancelled_drags(cx: &mut TestAppContext) {
    struct Tasks(Option<(usize, usize)>);
    impl Render for Tasks {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            div()
                .w(px(280.))
                .h(px(200.))
                .child(ReorderableListView::new(
                    "tasks",
                    4,
                    50.,
                    |i, _, _| i.to_string(),
                    move |i, j, _, cx| {
                        let _ = owner.update(cx, |s, cx| {
                            s.0 = Some((i, j));
                            cx.notify()
                        });
                    },
                ))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Tasks(None));
    cx.run_until_parked();
    for end in [TouchPhase::Cancelled, TouchPhase::Ended] {
        touch(cx, TouchPhase::Started, 260., 20.);
        touch(cx, TouchPhase::Moved, 260., 115.);
        touch(cx, end, 260., 115.);
        cx.update(|_, cx| {
            assert_eq!(
                root.read(cx).0,
                (end == TouchPhase::Ended).then_some((0, 2))
            )
        });
    }
    cx.simulate_accessibility_activation();
    let second = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Reorder 2"))
            .unwrap()
            .0
    });
    cx.simulate_accessibility_action(second, maui::accesskit::Action::Decrement, None);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, Some((1, 0))));
}

#[maui::test]
fn route_replacement_and_pop_to_keep_transient_overlays_out_of_depth(cx: &mut TestAppContext) {
    struct Root;
    impl Render for Root {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Root);
    cx.update(|w, cx| {
        Navigator::push::<(), _>("one", w, cx, |_, _, _| div()).detach();
        Navigator::push::<(), _>("two", w, cx, |_, _, _| div()).detach();
        Dialog::confirm("confirm").show(w, cx).detach();
        assert_eq!(Navigator::depth(w), 2);
        Navigator::replace::<(), _>("three", w, cx, |_, _, _| div()).detach();
        assert_eq!(Navigator::depth(w), 2);
        Navigator::pop_to(w, 1);
        assert_eq!(Navigator::depth(w), 1);
        assert!(Navigator::pop(w));
        assert_eq!(Navigator::depth(w), 0);
        assert!(!Navigator::pop(w));
    });
}

#[test]
fn locale_round_trips_dates_and_resolves_hour_cycle() {
    let us = MaterialStrings::EN_US;
    let gb = MaterialStrings::EN_GB;
    let cn = MaterialStrings::CHINESE;
    let d = Date::new(2028, 2, 29).unwrap();
    let t = Time::new(14, 15, 0, 0).unwrap();
    for (l, s) in [(us, "02/29/2028"), (gb, "29/02/2028"), (cn, "2028/02/29")] {
        assert_eq!(l.format_date(d), s);
        assert_eq!(l.parse_date(s), Some(d));
    }
    let locales = Localizations::default();
    assert_eq!(locales.resolve("en-Latn-US").format_date(d), "02/29/2028");
    let custom = MaterialStrings {
        date_pattern: "%d.%m.%Y",
        ..MaterialStrings::ENGLISH
    };
    let locales = locales.with("en-GB", custom);
    assert_eq!(locales.resolve("en_GB").format_date(d), "29.02.2028");
    assert_eq!(locales.resolve("en-US").format_date(d), "02/29/2028");
    assert_eq!(gb.parse_date("29/02/2027"), None);
    assert_eq!(us.format_time(t), "02:15 PM");
    assert_eq!(gb.format_time(t), "14:15");
}

#[maui::test]
fn long_press_on_an_interactive_card_consumes_the_tap(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Tile(usize, usize);
    impl Render for Tile {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let pressed = cx.processor(|s, (), _, cx| {
                s.1 += 1;
                cx.notify()
            });
            div().w(px(280.)).child(
                Card::interactive("open", "Details")
                    .selected(self.1 > 0)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.0 += 1;
                        cx.notify()
                    }))
                    .on_long_press(move |w, cx| pressed((), w, cx))
                    .child("Open"),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Tile::default());
    cx.run_until_parked();
    touch(cx, TouchPhase::Started, 80., 24.);
    cx.executor().advance_clock(Duration::from_millis(800));
    cx.run_until_parked();
    touch(cx, TouchPhase::Ended, 80., 24.);
    cx.update(|_, cx| {
        let s = root.read(cx);
        assert_eq!((s.0, s.1), (0, 1))
    });
    touch(cx, TouchPhase::Started, 80., 24.);
    touch(cx, TouchPhase::Ended, 80., 24.);
    cx.update(|_, cx| {
        let s = root.read(cx);
        assert_eq!((s.0, s.1), (1, 1))
    });
}

#[maui::test]
fn tooltip_respects_hover_delay_and_duration(cx: &mut TestAppContext) {
    struct Hint;
    impl Render for Hint {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(240.)).child(
                Tooltip::new(
                    "hint",
                    "More information",
                    div().h(px(44.)).w_full().child("Info"),
                )
                .trigger(TooltipTrigger::Hover)
                .prefer_above(true)
                .delay(Duration::from_millis(50))
                .duration(Duration::from_millis(300)),
            )
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Hint);
    cx.simulate_accessibility_activation();
    cx.simulate_mouse_move(point(px(100.), px(20.)), None, maui::Modifiers::none());
    cx.run_until_parked();
    assert!(!has(cx, "More information"));
    cx.executor().advance_clock(Duration::from_millis(60));
    cx.run_until_parked();
    assert!(has(cx, "More information"));
    cx.executor().advance_clock(Duration::from_millis(320));
    cx.run_until_parked();
    assert!(!has(cx, "More information"));
}

#[maui::test]
fn date_picker_skips_excluded_days_and_honors_upper_bound(cx: &mut TestAppContext) {
    struct Dates(Date);
    impl Render for Dates {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            DatePicker::new(
                "test",
                self.0,
                cx.processor(|s, d, _, cx| {
                    s.0 = d;
                    cx.notify()
                }),
            )
            .bounds(Date::new(2028, 2, 27).unwrap()..=Date::new(2028, 2, 29).unwrap())
            .selectable(|d| d.day() != 28)
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Dates(Date::new(2028, 2, 27).unwrap()));
    cx.run_until_parked();
    cx.simulate_keystrokes("tab right right");
    cx.update(|_, cx| assert_eq!(root.read(cx).0.day(), 29));
    cx.simulate_keystrokes("left");
    cx.update(|_, cx| assert_eq!(root.read(cx).0.day(), 27));
}

fn node_center(cx: &mut VisualTestContext, label: &str) -> maui::Point<maui::Pixels> {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let b = w
            .last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap_or_else(|| panic!("missing {label}"))
            .1
            .bounds()
            .unwrap();
        point(
            px((b.x0 + b.x1) as f32 / 2. / w.scale_factor()),
            px((b.y0 + b.y1) as f32 / 2. / w.scale_factor()),
        )
    })
}

#[maui::test]
fn cascading_menu_keeps_parent_and_accepts_pointer_in_child(cx: &mut TestAppContext) {
    struct Files(bool);
    impl Render for Files {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let choose = cx.processor(|s, (), _, cx| {
                s.0 = true;
                cx.notify()
            });
            div().w(px(120.)).child(
                MenuAnchor::new("files", "Files")
                    .item(MenuItem::new("Open", |_, _| {}))
                    .item(SubmenuButton::new(
                        "Export",
                        [MenuItem::new("Image", move |w, cx| choose((), w, cx))],
                    )),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Files(false));
    cx.simulate_resize(maui::size(px(920.), px(600.)));
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab down");
    let export = node_center(cx, "Export");
    cx.simulate_mouse_move(export, None, maui::Modifiers::none());
    cx.run_until_parked();
    assert!(has(cx, "Open"));
    let image = node_center(cx, "Image");
    assert!(image.x > export.x);
    cx.simulate_click(image, maui::Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert!(view.read(cx).0));
    assert!(!has(cx, "Open"));
}

#[maui::test]
fn search_route_isolates_the_draft_restores_focus_and_commits_once(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Search(String, Vec<String>);
    impl Render for Search {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let entity = cx.entity();
            let select = cx.processor(|s, value: maui::SharedString, _, cx| {
                s.1.push(value.to_string());
                cx.notify()
            });
            SearchAnchor::new(
                "find",
                self.0.clone(),
                ["Blue", "Black", "Green"],
                move |v, cx| {
                    entity.update(cx, |s, cx| {
                        s.0 = v;
                        cx.notify()
                    })
                },
            )
            .label("Find")
            .full_screen(true)
            .history(["Recent"])
            .empty_message("No matches")
            .on_select(move |v, w, cx| select(v, w, cx))
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Search::default());
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab enter");
    cx.simulate_event(maui::KeyUpEvent {
        keystroke: maui::Keystroke::parse("enter").unwrap(),
    });
    cx.run_until_parked();
    assert!(has(cx, "Recent"));
    cx.simulate_input("bl");
    assert!(has(cx, "Black") && !has(cx, "Recent"));
    cx.simulate_keystrokes("escape");
    cx.update(|w, cx| {
        assert_eq!(Navigator::depth(w), 0);
        assert!(view.read(cx).0.is_empty())
    });
    cx.simulate_keystrokes("enter");
    cx.simulate_event(maui::KeyUpEvent {
        keystroke: maui::Keystroke::parse("enter").unwrap(),
    });
    cx.run_until_parked();
    cx.simulate_input("bl");
    cx.simulate_keystrokes("down enter");
    cx.update(|w, cx| {
        assert_eq!(Navigator::depth(w), 0);
        assert_eq!(view.read(cx).0, "Black");
        assert_eq!(view.read(cx).1, ["Black"]);
    });
}

fn scroll_at(cx: &mut VisualTestContext, y: f32, dy: f32) {
    cx.simulate_event(maui::ScrollEvent {
        position: point(px(24.), px(y)),
        delta: maui::ScrollDelta::Pixels(point(px(0.), px(dy))),
        ..Default::default()
    });
    cx.run_until_parked();
}

#[maui::test]
fn nested_scroll_consumes_each_pixel_once_and_floats_on_reverse(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Scroll {
        body: maui::ScrollHandle,
        floating: bool,
        snap: bool,
    }
    impl Render for Scroll {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(320.)).h(px(480.)).child(
                NestedScrollView::new(
                    "nested",
                    SliverAppBar::new(AppBar::new("bar", "Title"))
                        .flexible_space(FlexibleSpaceBar::new(div(), 100.))
                        .floating(self.floating)
                        .snap(self.snap),
                )
                .track(&self.body)
                .child(div().flex_none().h(px(1400.))),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Scroll::default());
    cx.run_until_parked();
    let check = |cx: &mut VisualTestContext, top: f32, offset: f32| {
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            let body = &view.read(cx).body;
            assert_eq!(body.bounds().top(), px(top));
            assert_eq!(body.offset().y, px(offset));
        })
    };
    check(cx, 164., 0.);
    scroll_at(cx, 300., -45.);
    check(cx, 119., 0.);
    scroll_at(cx, 300., -80.);
    check(cx, 64., -25.);
    scroll_at(cx, 300., 50.);
    check(cx, 89., 0.);
    scroll_at(cx, 24., -75.);
    check(cx, 64., -50.);
    cx.update(|_, cx| {
        view.update(cx, |s, cx| {
            s.floating = true;
            s.snap = true;
            cx.notify()
        })
    });
    scroll_at(cx, 300., 20.);
    check(cx, 84., -50.);
    cx.executor().advance_clock(Duration::from_millis(120));
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(250));
    check(cx, 164., -50.);
}

#[maui::test]
fn ink_layers_keep_simultaneous_presses_separate_and_expire(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Surfaces {
        outer: MaterialInkController,
        inner: MaterialInkController,
    }
    impl Render for Surfaces {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Material::new("surface")
                .radius(18.)
                .controller(&self.outer)
                .child(
                    InkResponse::new("one", "One")
                        .on_click(|_, _, _| {})
                        .child(div().size(px(64.))),
                )
                .child(
                    InkWell::new("two", "Two")
                        .on_click(|_, _, _| {})
                        .child(div().size(px(64.))),
                )
                .child(
                    Material::new("inside").controller(&self.inner).child(
                        InkResponse::new("three", "Three")
                            .on_click(|_, _, _| {})
                            .child(div().size(px(64.))),
                    ),
                )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Surfaces::default());
    cx.simulate_accessibility_activation();
    for label in ["One", "Two", "Three"] {
        let position = node_center(cx, label);
        cx.simulate_click(position, maui::Modifiers::none());
    }
    cx.update(|w, cx| {
        let s = view.read(cx);
        assert_eq!(s.outer.active_count(cx), 2);
        assert_eq!(s.inner.active_count(cx), 1);
        s.outer.clear(w);
        assert_eq!(s.outer.active_count(cx), 0);
        assert_eq!(s.inner.active_count(cx), 1);
    });
    cx.executor().advance_clock(Duration::from_millis(350));
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(view.read(cx).inner.active_count(cx), 0);
    });
}

#[maui::test]
fn scoped_property_reads_live_selection_focus_press_error_and_disabled(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Controls(Rc<std::cell::RefCell<Vec<WidgetState>>>);
    impl Render for Controls {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let seen = self.0.clone();
            let colors = WidgetStateProperty::resolve_with(move |state| {
                seen.borrow_mut().push(state);
                (maui::transparent_black(), maui::rgb(0x020202).into())
            });
            colors.scope(
                div()
                    .flex()
                    .flex_col()
                    .w(px(400.))
                    .child(Checkbox::new("check", "Keep", true, |_, _, _| {}))
                    .child(Switch::new("switch", "Blocked", false, |_, _, _| {}).disabled(true))
                    .child(
                        TextField::new("field", "", |_, _| {})
                            .label("Name")
                            .error("Required"),
                    ),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Controls::default());
    cx.simulate_accessibility_activation();
    let center = node_center(cx, "Keep");
    cx.simulate_keystrokes("tab space");
    let seen = cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        view.read(cx).0.clone()
    });
    assert!(seen.borrow().iter().any(|s| s.error));
    assert!(seen.borrow().iter().any(|s| s.disabled));
    assert!(
        seen.borrow()
            .iter()
            .any(|s| s.selected && s.input.focused && s.input.pressed)
    );
    cx.simulate_event(maui::KeyUpEvent {
        keystroke: maui::Keystroke::parse("space").unwrap(),
    });
    seen.borrow_mut().clear();
    cx.simulate_keystrokes("tab");
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(seen.borrow().iter().any(|s| s.error && s.input.focused));
    seen.borrow_mut().clear();
    cx.simulate_mouse_move(center, None, maui::Modifiers::none());
    cx.update(|w, cx| w.draw(cx).clear(cx));
    assert!(
        seen.borrow()
            .iter()
            .any(|s| s.selected && s.input.hovered && !s.input.pressed)
    );
}

#[maui::test]
fn calendar_searches_past_a_year_and_cancels_obsolete_moves(cx: &mut TestAppContext) {
    struct Dates(Date);
    impl Render for Dates {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            DatePicker::new(
                "calendar",
                self.0,
                cx.processor(|s, d, _, cx| {
                    s.0 = d;
                    cx.notify()
                }),
            )
            .bounds(Date::new(2026, 12, 1).unwrap()..=Date::new(2030, 12, 1).unwrap())
            .selectable(|d| {
                d.year() == 2030 || d.year() < 2027 || d == Date::new(2027, 1, 1).unwrap()
            })
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Dates(Date::new(2027, 1, 1).unwrap()));
    cx.run_until_parked();
    cx.simulate_accessibility_activation();
    let date = node_center(cx, "2027-01-01");
    cx.simulate_click(date, maui::Modifiers::none());
    cx.simulate_keystrokes("right left");
    cx.executor().advance_clock(Duration::from_millis(20));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(view.read(cx).0, Date::new(2026, 12, 31).unwrap()));
    cx.simulate_keystrokes("right right");
    cx.executor().advance_clock(Duration::from_millis(20));
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(view.read(cx).0, Date::new(2030, 1, 1).unwrap()));
}

#[maui::test]
fn paginated_table_uses_absolute_rows_and_announces_sort_order(cx: &mut TestAppContext) {
    struct Source;
    impl DataTableSource for Source {
        fn row_count(&self) -> usize {
            5
        }
        fn cell(
            &self,
            row: usize,
            _: usize,
            _: &mut Window,
            _: &mut maui::App,
        ) -> maui::AnyElement {
            assert!(row < 5);
            format!("record {row}").into_any_element()
        }
    }
    #[derive(Default)]
    struct Table {
        ascending: bool,
        page: usize,
        selected: Option<usize>,
    }
    impl Render for Table {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let table = DataTable::new(
                "table",
                [DataColumn::new("Name").on_sort(cx.processor(|s, a, _, cx| {
                    s.ascending = a;
                    cx.notify()
                }))],
                Rc::new(Source),
            )
            .sorted(0, self.ascending)
            .on_select(cx.processor(|s, i, _, cx| {
                s.selected = Some(i);
                cx.notify()
            }));
            div().w(px(380.)).h(px(280.)).child(PaginatedDataTable::new(
                table,
                2,
                self.page,
                cx.processor(|s, i, _, cx| {
                    s.page = i;
                    cx.notify()
                }),
            ))
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Table::default());
    cx.simulate_accessibility_activation();
    for label in ["Name", "Next item", "Next item"] {
        let position = node_center(cx, label);
        cx.simulate_click(position, maui::Modifiers::none());
        cx.run_until_parked();
    }
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let nodes = &w.last_a11y_tree_update().unwrap().nodes;
        let get = |role| {
            nodes
                .iter()
                .find(|(_, node)| node.role() == role)
                .map(|p| &p.1)
                .unwrap()
        };
        assert_eq!(get(maui::Role::Table).row_count(), Some(6));
        assert_eq!(
            get(maui::Role::ColumnHeader).sort_direction(),
            Some(maui::accesskit::SortDirection::Ascending)
        );
        assert_eq!(get(maui::Role::GridCell).row_index(), Some(5));
        assert_eq!(view.read(cx).page, 2);
    });
    cx.simulate_click(point(px(36.), px(76.)), maui::Modifiers::none());
    cx.update(|_, cx| assert_eq!(view.read(cx).selected, Some(4)));
}

#[maui::test]
fn arbitrary_weighted_carousel_preserves_large_indices(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Pages(Rc<std::cell::RefCell<Vec<usize>>>);
    impl Render for Pages {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.borrow_mut().clear();
            let visible = self.0.clone();
            Carousel::new(
                "big",
                "Albums",
                50_000_000,
                49_999_999,
                move |index, _, _| {
                    visible.borrow_mut().push(index);
                    div().size_full()
                },
                |_, _, _| {},
            )
            .weights([4, 3, 2, 1])
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Pages::default());
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(
            &*view.read(cx).0.borrow(),
            &[49_999_996, 49_999_997, 49_999_998, 49_999_999]
        );
    });
}

#[maui::test]
fn child_viewport_passes_only_remaining_distance_to_collapsing_header(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Stack {
        inner: maui::ScrollHandle,
        body: maui::ScrollHandle,
    }
    impl Render for Stack {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().w(px(300.)).h(px(500.)).child(
                NestedScrollView::new(
                    "nested",
                    SliverAppBar::new(AppBar::new("bar", "Folders"))
                        .flexible_space(FlexibleSpaceBar::new(div(), 60.)),
                )
                .track(&self.body)
                .child(
                    div().h(px(180.)).flex_none().child(
                        ScrollView::new("child")
                            .track(&self.inner)
                            .child(div().h(px(260.)).flex_none()),
                    ),
                )
                .child(div().h(px(1200.)).flex_none()),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Stack::default());
    cx.run_until_parked();
    for (dy, inner, top) in [(-50., -50., 124.), (-50., -80., 104.), (-20., -80., 84.)] {
        scroll_at(cx, 160., dy);
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            let s = view.read(cx);
            assert_eq!(s.inner.offset().y, px(inner));
            assert_eq!(s.body.bounds().top(), px(top));
            assert_eq!(s.body.offset().y, px(0.));
        });
    }
}

#[maui::test]
fn changing_pages_reveals_headers_and_keeps_the_horizontal_offset(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Table {
        page: usize,
        scroll: maui::ScrollHandle,
    }
    struct Rows;
    impl DataTableSource for Rows {
        fn row_count(&self) -> usize {
            200
        }
        fn cell(
            &self,
            row: usize,
            _: usize,
            _: &mut Window,
            _: &mut maui::App,
        ) -> maui::AnyElement {
            row.to_string().into_any_element()
        }
    }
    impl Render for Table {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let table = DataTable::new(
                "table",
                [DataColumn::new("Record").width(760.)],
                Rc::new(Rows),
            )
            .track(&self.scroll);
            div().w(px(340.)).h(px(250.)).child(PaginatedDataTable::new(
                table,
                100,
                self.page,
                cx.processor(|s, i, _, cx| {
                    s.page = i;
                    cx.notify()
                }),
            ))
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Table::default());
    cx.simulate_accessibility_activation();
    cx.update(|w, cx| {
        view.read(cx).scroll.set_offset(point(px(-60.), px(-150.)));
        w.draw(cx).clear(cx);
        assert_eq!(view.read(cx).scroll.offset().y, px(-150.));
    });
    let next = node_center(cx, "Next item");
    cx.simulate_click(next, maui::Modifiers::none());
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(view.read(cx).page, 1);
        assert_eq!(view.read(cx).scroll.offset(), point(px(-60.), px(0.)));
    });
}

#[maui::test]
fn unpinned_toolbar_collapses_even_with_a_short_body(cx: &mut TestAppContext) {
    struct Short(maui::ScrollHandle);
    impl Render for Short {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div().size(px(350.)).child(
                NestedScrollView::new(
                    "scroll",
                    SliverAppBar::new(AppBar::new("title", "Notes").size(AppBarSize::Large))
                        .pinned(false),
                )
                .track(&self.0)
                .child("Short"),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Short(maui::ScrollHandle::new()));
    cx.run_until_parked();
    for (dy, top) in [(-60., 60.), (-120., 0.), (60., 60.), (160., 120.)] {
        scroll_at(cx, 215., dy);
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            assert_eq!(view.read(cx).0.bounds().top(), px(top));
            assert_eq!(view.read(cx).0.offset().y, px(0.));
        });
    }
}
