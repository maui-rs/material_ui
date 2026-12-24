use material_ui::*;
use maui::{
    Context, TestAppContext, TouchPhase, VisualTestContext, Window, div, point, prelude::*, px,
    size,
};
use std::time::Duration;

fn frame(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|w, cx| {
        w.simulate_next_frame(cx);
        w.draw(cx).clear(cx);
    });
    cx.run_until_parked();
}

fn rect(cx: &mut VisualTestContext, label: &str) -> Option<[i32; 4]> {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let scale = w.scale_factor() as f64;
        let n = &w
            .last_a11y_tree_update()?
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))?
            .1;
        let b = n.bounds()?;
        Some([b.x0, b.y0, b.x1, b.y1].map(|x| (x / scale).round() as i32))
    })
}

struct Screen;
impl Render for Screen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Scaffold::new()
            .navigation(
                NavigationBar::new("nav", ["One", "Two", "Three"], 0, |_, _, _| {}).icons([
                    Icon::Home,
                    Icon::Clock,
                    Icon::Star,
                ]),
            )
            .floating_action_button(
                FloatingActionButton::new("fab", "Fab", Icon::Home).on_click(|_, _, _| {}),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        IconButton::new("small", "Small", Icon::Home)
                            .size(ButtonSize::ExtraSmall)
                            .width(IconWidth::Narrow)
                            .on_click(|_, _, _| {}),
                    )
                    .child(Button::new("plain", "Plain").on_click(|_, _, _| {}))
                    .child(
                        InputChip::new("tag", "Tag")
                            .on_click(|_, _, _| {})
                            .on_remove(|_, _, _| {}),
                    )
                    .child(Checkbox::new("cb", "Check", true, |_, _, _| {})),
            )
    }
}

#[maui::test]
fn notice_position(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.platform_window()
        .simulate_resize(size(px(390.), px(844.)));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    cx.update(|w, cx| {
        Snackbar::new("saved", "Saved")
            .action("Undo", |_, _, _| {})
            .show(w, cx)
            .detach()
    });
    frame(cx, 0);
    frame(cx, 750);
    let initial = rect(cx, "Saved").expect("notice should be visible");
    cx.platform_window()
        .simulate_resize(size(px(390.), px(644.)));
    frame(cx, 50);
    cx.platform_window()
        .simulate_insets_change(maui::WindowInsets {
            ime: maui::Edges {
                bottom: px(240.),
                ..Default::default()
            },
            ..Default::default()
        });
    frame(cx, 50);
    let ime = rect(cx, "Saved").expect("notice should be visible over the keyboard");
    frame(cx, 3500);
    frame(cx, 800);
    assert!(rect(cx, "Undo").is_some(), "action remains available");
    assert!(
        ime[1] >= 0 && ime[3] <= 644 - 240,
        "notification out of view with IME: {ime:?}"
    );
    assert!(
        initial[1] > 844 / 2 && initial[3] < 781,
        "should be above the navigation bar near the bottom: {initial:?}"
    );
}

fn touch(cx: &mut VisualTestContext, phase: TouchPhase, x: f32, y: f32) {
    cx.simulate_event(maui::TouchEvent {
        id: maui::TouchId(1),
        phase,
        position: point(px(x), px(y)),
        ..Default::default()
    });
    cx.run_until_parked();
}

#[maui::test]
fn disabled_tab_swipe(cx: &mut TestAppContext) {
    struct View(TabController);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(320.))
                .child(Tabs::controlled("strip", ["One", "Two", "Three"], &self.0).disabled([1]))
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
    frame(cx, 550);
    let index = cx.update(|_, cx| root.read(cx).0.index());
    assert_ne!(index, 1, "swiping opened the disabled second tab");
}

#[maui::test]
fn dialog_scope(cx: &mut TestAppContext) {
    struct View;
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            DialogTheme {
                max_width: Some(275.),
                ..Default::default()
            }
            .scope(
                MaterialStrings {
                    confirm: "ConfirmHere",
                    cancel: "CancelHere",
                    ..MaterialStrings::ENGLISH
                }
                .scope(Button::new("open", "Open").on_click(|_, w, cx| {
                    assert_eq!(Theme::current(w, cx).dialogs.max_width, Some(275.));
                    Dialog::confirm("Example").show(w, cx).detach()
                })),
            )
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| View);
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let button = cx.update(|w, _| {
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Open"))
            .unwrap()
            .0
    });
    cx.simulate_accessibility_action(button, maui::accesskit::Action::Click, None);
    cx.run_until_parked();
    frame(cx, 0);
    frame(cx, 800);
    cx.update(|w, _| {
        let labels = w
            .last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .filter_map(|(_, n)| n.label())
            .collect::<Vec<_>>();
        assert!(labels.contains(&"Example"));
        assert!(
            labels.contains(&"ConfirmHere") && labels.contains(&"CancelHere"),
            "dialog lost local overrides"
        );
    });
}

#[maui::test]
fn sustained_edge_drag(cx: &mut TestAppContext) {
    let now = run_edge(cx, 0);
    let held = run_edge(cx, 120);
    assert!(
        held > now,
        "edge drag stopped when the pointer stopped moving, immediate {now}, held {held}"
    );
}

fn run_edge(cx: &mut TestAppContext, frames: usize) -> usize {
    struct Tasks(Option<(usize, usize)>);
    impl Render for Tasks {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            div()
                .w(px(280.))
                .h(px(200.))
                .child(ReorderableListView::new(
                    "rows",
                    100,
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
    touch(cx, TouchPhase::Started, 260., 20.);
    touch(cx, TouchPhase::Moved, 260., 199.);
    for _ in 0..frames {
        frame(cx, 16);
    }
    touch(cx, TouchPhase::Ended, 260., 199.);
    cx.update(|_, cx| root.read(cx).0.expect("a drop should complete").1)
}

#[maui::test]
fn disabled_accessories(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Form {
        calls: usize,
        disabled: bool,
    }
    impl Render for Form {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            div().w(px(320.)).child(
                TextField::new("field", "abc", |_, _| {})
                    .label("Name")
                    .trailing(IconButton::new("clear", "Delete", Icon::Close).on_click(
                        move |_, _, cx| {
                            let _ = owner.update(cx, |v, cx| {
                                v.calls += 1;
                                cx.notify()
                            });
                        },
                    ))
                    .disabled(self.disabled),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Form::default());
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let [x0, y0, x1, y1] = rect(cx, "Delete").expect("enabled action is present");
    let at = point(px((x0 + x1) as f32 / 2.), px((y0 + y1) as f32 / 2.));
    cx.simulate_click(at, maui::Modifiers::none());
    frame(cx, 50);
    cx.update(|_, cx| {
        root.update(cx, |s, cx| {
            assert_eq!(s.calls, 1, "the enabled action should receive clicks");
            s.disabled = true;
            s.calls = 0;
            cx.notify();
        })
    });
    frame(cx, 50);
    cx.simulate_click(at, maui::Modifiers::none());
    frame(cx, 50);
    cx.update(|_, cx| {
        assert_eq!(
            root.read(cx).calls,
            0,
            "the disabled field accepted a suffix click"
        )
    });
}

#[maui::test]
fn editor_combining_mark(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Edit(String);
    impl Render for Edit {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            maui::ui::TextField::new("name", self.0.clone(), move |s, cx| {
                let _ = owner.update(cx, |e, cx| {
                    e.0 = s;
                    cx.notify()
                });
            })
            .max_length(1)
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Edit::default());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab");
    cx.simulate_input("e");
    cx.update(|_, cx| cx.write_to_clipboard(maui::ClipboardItem::new_string("\u{0301}X".into())));
    cx.simulate_keystrokes("ctrl-v");
    cx.run_until_parked();
    cx.update(|_, cx| {
        assert_eq!(
            &root.read(cx).0,
            "e\u{0301}",
            "retain the combining accent when dropping X"
        )
    });
}

#[maui::test]
fn grid_direction(cx: &mut TestAppContext) {
    struct Grid;
    impl DataTableSource for Grid {
        fn row_count(&self) -> usize {
            3
        }
        fn cell(&self, r: usize, c: usize, _: &mut Window, _: &mut maui::App) -> maui::AnyElement {
            format!("{r}+{c}").into_any_element()
        }
    }
    impl Render for Grid {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(320.))
                .child(
                    div()
                        .flex()
                        .w_full()
                        .child(Button::new("x", "Left").on_click(|_, _, _| {}))
                        .child(Button::new("y", "Right").on_click(|_, _, _| {})),
                )
                .child(div().w_full().h(px(208.)).child(DataTable::new(
                    "grid",
                    [DataColumn::new("First"), DataColumn::new("Second")],
                    std::rc::Rc::new(Grid),
                )))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Grid);
    cx.platform_window()
        .simulate_resize(size(px(320.), px(500.)));
    cx.simulate_accessibility_activation();
    for rtl in [false, true] {
        cx.platform_window()
            .simulate_preferences_change(maui::SystemPreferences {
                right_to_left: rtl,
                ..Default::default()
            });
        frame(cx, 50);
        let x = |cx: &mut VisualTestContext, label: &str| rect(cx, label).unwrap()[0];
        assert_eq!(
            x(cx, "Left") > x(cx, "Right"),
            rtl,
            "control row should follow direction"
        );
        assert_eq!(
            x(cx, "First") > x(cx, "Second"),
            rtl,
            "grid columns should follow direction"
        );
    }
}

#[test]
fn local_geometry_preserves_outer_colors_and_button_size() {
    let colors = ColorScheme::light();
    let outer = InputDecorationTheme {
        fill: Some(colors.primary),
        ..Default::default()
    };
    let inner = InputDecorationTheme {
        radius: Some(8.),
        ..Default::default()
    };
    let combined = outer.merge(inner);
    assert_eq!(combined.fill, outer.fill);
    assert_eq!(combined.radius, inner.radius);
    let base = ButtonTheme {
        size: Some(ButtonSize::Large),
        ..Default::default()
    };
    let accent = ButtonTheme {
        style: Some(ButtonStyle::Tonal),
        ..Default::default()
    };
    assert_eq!(base.merge(accent).size, base.size);
    assert_eq!(base.merge(accent).style, accent.style);
}

#[maui::test]
fn validate_one_field_without_submitting(cx: &mut TestAppContext) {
    let state = cx.new(|_| {
        FormState::new(["a", "b"].map(|name| {
            FormField::new(name, name)
                .validate(|text, _| text.is_empty().then(|| "Required".into()))
        }))
        .autovalidate(AutovalidateMode::Disabled)
        .on_submit(|_, _, _| panic!("unexpected submission"))
    });
    state.update(cx, |s, cx| {
        assert!(!s.validate_field("a", cx));
        assert_eq!(s.error("a"), Some("Required"));
        assert_eq!(s.error("b"), None);
        s.set("a", "ok".to_string(), cx);
        assert!(!s.validate(cx));
        assert_eq!(s.error("a"), None);
        assert_eq!(s.error("b"), Some("Required"));
        s.reset(cx);
        assert!(!s.is_dirty());
        assert!(s.error("b").is_none());
    });
}

#[maui::test]
fn disabled_searchable_dropdown_never_opens(cx: &mut TestAppContext) {
    struct Demo(MenuController);
    impl Render for Demo {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            DropdownMenu::entries(
                "list",
                "Country",
                [MenuEntry::new(1, "France").disabled(true)],
                None,
                |_, _, _| panic!("disabled option"),
            )
            .searchable(true)
            .menu_controller(&self.0)
        }
    }
    let menu = MenuController::default();
    let (_, cx) = cx.add_window_view(|_, _| Demo(menu.clone()));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    cx.update(|w, cx| menu.open(w, cx));
    frame(cx, 500);
    assert!(rect(cx, "France").is_none());
    cx.update(|w, _| {
        let (_, node) = w
            .last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some("Country"))
            .unwrap();
        assert!(node.is_disabled());
    });
}

#[maui::test]
fn a_route_can_veto_back_then_allow_it(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    let allow = std::rc::Rc::new(std::cell::Cell::new(false));
    let permission = allow.clone();
    cx.update(|w, cx| {
        Navigator::push(
            "Edit",
            w,
            cx,
            move |answer: maui::ui::Response<()>, _, _| {
                let permission = permission.clone();
                answer.on_dismiss_request(move || permission.get());
                div().child("Contents")
            },
        )
        .detach();
    });
    frame(cx, 0);
    frame(cx, 700);
    cx.update(|w, _| {
        assert_eq!(Navigator::depth(w), 1);
        assert!(!Navigator::pop(w));
        assert!(!w.try_pop_routes_to(0));
        assert_eq!(Navigator::depth(w), 1);
        allow.set(true);
        assert!(Navigator::pop(w));
    });
    frame(cx, 700);
    cx.update(|w, _| assert_eq!(Navigator::depth(w), 0));
}

#[maui::test]
fn variable_row_order_and_drag_callbacks(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Tasks {
        started: Option<usize>,
        end: Option<usize>,
        moved: Option<(usize, usize)>,
    }
    impl Render for Tasks {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            div().w(px(280.)).h(px(300.)).child(
                ReorderableListView::new(
                    "tasks",
                    4,
                    50.,
                    |i, _, _| i.to_string(),
                    move |a, b, _, cx| {
                        let _ = owner.update(cx, |s, cx| {
                            s.moved = Some((a, b));
                            cx.notify()
                        });
                    },
                )
                .row_heights([52., 110., 60., 48.])
                .row_key(|i| ("task", i).into())
                .on_start(cx.processor(|s, i, _, _| s.started = Some(i)))
                .on_end(cx.processor(|s, i, _, _| s.end = i)),
            )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Tasks::default());
    frame(cx, 0);
    touch(cx, TouchPhase::Started, 260., 20.);
    touch(cx, TouchPhase::Moved, 260., 142.);
    frame(cx, 16);
    touch(cx, TouchPhase::Ended, 260., 142.);
    cx.update(|_, cx| {
        let tasks = view.read(cx);
        assert_eq!(tasks.started, Some(0));
        assert_eq!(tasks.end, Some(1));
        assert_eq!(tasks.moved, Some((0, 1)));
    });
}

#[maui::test]
fn remote_retry_replaces_previous_error(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};
    struct Editor {
        attempt: Rc<Cell<u32>>,
        controller: SuggestionController,
    }
    impl Render for Editor {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let attempt = self.attempt.clone();
            Autocomplete::try_remote(
                "remote",
                "a",
                move |_| {
                    let n = attempt.get();
                    attempt.set(n + 1);
                    async move {
                        if n == 0 {
                            Err("Offline".into())
                        } else {
                            Ok(vec![MenuEntry::new(1, "Amber")])
                        }
                    }
                },
                |_, _| {},
                |_, _, _| {},
            )
            .debounce(Duration::ZERO)
            .controller(&self.controller)
            .editor(|binding| {
                assert_eq!(binding.value, "a");
                binding.field.trailing(
                    IconButton::new("clear", "Clear suggestion", Icon::Close)
                        .on_click(|_, _, _| {}),
                )
            })
            .container(|field, status| {
                div()
                    .id("results")
                    .role(maui::Role::Group)
                    .aria_label("Remote results")
                    .flex()
                    .flex_col()
                    .child(field)
                    .children(status)
            })
            .status(|s| {
                div()
                    .id("status")
                    .role(maui::Role::Status)
                    .aria_label(format!("{s:?}"))
            })
        }
    }
    let controller = SuggestionController::default();
    let attempt = Rc::new(Cell::new(0));
    let (_, cx) = cx.add_window_view(|_, _| Editor {
        attempt: attempt.clone(),
        controller: controller.clone(),
    });
    cx.simulate_accessibility_activation();
    frame(cx, 1);
    frame(cx, 10);
    assert_eq!(attempt.get(), 1);
    assert!(rect(cx, "Remote results").is_some());
    assert!(rect(cx, "Clear suggestion").is_some());
    assert!(rect(cx, "Failed(\"Offline\")").is_some());
    cx.update(|w, _| controller.refresh(w));
    frame(cx, 1);
    frame(cx, 10);
    assert_eq!(attempt.get(), 2);
    assert!(rect(cx, "Failed(\"Offline\")").is_none());
    assert!(rect(cx, "Clear suggestion").is_some());
    frame(cx, 10);
    assert_eq!(attempt.get(), 2);
}

#[maui::test]
fn horizontal_scrollbar_uses_x_offset_and_fades(cx: &mut TestAppContext) {
    struct View(maui::ScrollHandle);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ScrollbarTheme {
                thickness: Some(7.),
                leading: Some(true),
                ..Default::default()
            }
            .scope(
                ScrollView::new("pan")
                    .track(&self.0)
                    .horizontal(true)
                    .child(div().flex_none().w(px(900.)).h_full()),
            )
        }
    }
    let handle = maui::ScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| View(handle.clone()));
    cx.simulate_resize(size(px(300.), px(240.)));
    frame(cx, 0);
    assert_eq!(handle.max_offset().x, px(600.));
    handle.set_offset(point(px(-300.), px(0.)));
    frame(cx, 16);
    let thumb = |cx: &mut VisualTestContext| {
        cx.update(|w, _| {
            let scale = w.scale_factor();
            w.painted_quads()
                .into_iter()
                .find(|q| q.bounds.size.height.0 / scale == 7.)
                .map(|q| (q.bounds.origin.x.0 / scale, q.bounds.origin.y.0 / scale))
        })
    };
    let (x, y) = thumb(cx).expect("horizontal thumb");
    assert!((x - 100.).abs() < 1. && y < 8.);
    frame(cx, 1200);
    assert!(thumb(cx).is_none());
}

#[maui::test]
fn manual_tooltips_are_exclusive_within_a_window(cx: &mut TestAppContext) {
    struct View([TooltipController; 2]);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            // Both targets stretch to the viewport height. The hint must still fit.
            div()
                .flex()
                .children(self.0.iter().enumerate().map(|(i, c)| {
                    Tooltip::new(i, format!("Help {i}"), div().size(px(48.)).child("Info"))
                        .trigger(TooltipTrigger::Manual)
                        .controller(c)
                }))
        }
    }
    let controllers = [TooltipController::default(), TooltipController::default()];
    let (_, cx) = cx.add_window_view(|_, _| View(controllers.clone()));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    cx.simulate_resize(size(px(320.), px(240.)));
    for (i, c) in controllers.iter().enumerate() {
        cx.update(|w, cx| c.show(w, cx));
        frame(cx, 1);
        frame(cx, 650);
        let [_, top, _, bottom] = rect(cx, &format!("Help {i}")).expect("visible hint");
        assert!(top >= 0 && bottom <= 240 && bottom > top);
        assert!(rect(cx, &format!("Help {}", 1 - i)).is_none());
    }
    cx.update(|_, cx| controllers[1].hide(cx));
    frame(cx, 600);
    assert!(rect(cx, "Help 1").is_none());
}

#[maui::test]
fn select_all_preserves_paragraph_boundaries(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct View(String);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let view = cx.weak_entity();
            SelectionArea::new("text", maui::rgb(0xaabbcc).into())
                .text("Hello")
                .block("🦀 Rust", |text| div().p(px(12.)).child(text))
                .on_change(move |s, cx| {
                    let _ = view.update(cx, |view, _| view.0 = s.to_string());
                })
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View::default());
    frame(cx, 0);
    cx.simulate_keystrokes("tab ctrl-a");
    frame(cx, 0);
    cx.update(|_, cx| assert_eq!(root.read(cx).0, "Hello\n🦀 Rust"));
}

#[maui::test]
fn controlled_tab_progress_and_immediate_jump(cx: &mut TestAppContext) {
    struct View(TabController);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .size_full()
                .flex()
                .flex_col()
                .child(Tabs::controlled("tabs", ["One", "Two", "Three"], &self.0).disabled([1]))
                .child(TabBarView::new("content", &self.0, |i, _, _| i.to_string()))
        }
    }
    let events = std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
    let log = events.clone();
    let controller =
        TabController::new(3, 0).on_progress(move |i, x, _| log.borrow_mut().push((i, x)));
    let (_, cx) = cx.add_window_view(|_, _| View(controller.clone()));
    frame(cx, 0);
    cx.update(|w, cx| controller.jump_to(1, w, cx));
    assert_eq!(controller.index(), 0);
    cx.update(|w, cx| controller.select(2, w, cx));
    frame(cx, 16);
    frame(cx, 16);
    assert!(events.borrow().iter().any(|(i, x)| *i == 2 && *x < 0.));
    cx.update(|w, cx| controller.jump_to(0, w, cx));
    frame(cx, 16);
    assert_eq!(controller.position(), (0, 0.));
}

#[maui::test]
fn slider_delivers_a_single_start_and_release(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct View(Vec<&'static str>);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let start = cx.weak_entity();
            let end = start.clone();
            div().w(px(240.)).child(
                Slider::new(
                    "volume",
                    "Volume",
                    ValueRange::new(0., 100.),
                    30.,
                    |_, _, _| {},
                )
                .on_change_start(move |_, cx| {
                    let _ = start.update(cx, |v, _| v.0.push("start"));
                })
                .on_change_end(move |_, cx| {
                    let _ = end.update(cx, |v, _| v.0.push("end"));
                }),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View::default());
    frame(cx, 0);
    let at = |x| point(px(x), px(24.));
    let left = maui::MouseButton::Left;
    cx.simulate_mouse_down(at(50.), left, Default::default());
    cx.simulate_mouse_move(at(180.), left, Default::default());
    cx.simulate_mouse_up(at(180.), left, Default::default());
    cx.update(|_, cx| assert_eq!(root.read(cx).0, ["start", "end"]));
}

#[maui::test]
fn padded_targets_are_distinct_and_match_touch_bounds(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Targets([u8; 2]);
    impl Render for Targets {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            Theme {
                tap_target: TapTargetSize::Padded,
                ..Theme::light()
            }
            .scope(
                div()
                    .flex()
                    .flex_col()
                    .items_start()
                    .child(
                        IconButton::new("small", "Small", Icon::Home)
                            .size(ButtonSize::ExtraSmall)
                            .width(IconWidth::Narrow)
                            .on_click(|_, _, _| {}),
                    )
                    .child(Button::new("button", "Go").on_click(|_, _, _| {}))
                    .child(Checkbox::new("check", "C", false, |_, _, _| {}))
                    .child(
                        InputChip::new("tag", "X")
                            .on_click(cx.listener(|this, _, _, _| this.0[0] += 1))
                            .on_remove(cx.listener(|this, _, _, _| this.0[1] += 1)),
                    ),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Targets::default());
    cx.simulate_resize(size(px(350.), px(420.)));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    for name in ["Small", "Go", "C", "X", "Remove X"] {
        let [left, top, right, bottom] = rect(cx, name).unwrap();
        assert!(
            right - left >= 48 && bottom - top >= 48,
            "{name} is smaller than 48 × 48"
        );
    }
    let [_, top, end, _] = rect(cx, "X").unwrap();
    let [start, _, _, _] = rect(cx, "Remove X").unwrap();
    assert!(end <= start);
    for (x, expected) in [(end - 3, [1, 0]), (start + 3, [1, 1])] {
        touch(cx, TouchPhase::Started, x as f32, (top + 24) as f32);
        touch(cx, TouchPhase::Ended, x as f32, (top + 24) as f32);
        cx.update(|_, cx| assert_eq!(root.read(cx).0, expected));
    }
}

#[maui::test]
fn flexible_header_keeps_its_bottom_slot_and_releases_stretch(cx: &mut TestAppContext) {
    struct View(maui::ScrollHandle);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let header = SliverAppBar::new(
                AppBar::new("title", "Inbox").bottom(div().h(px(40.)).child("Pinned")),
            )
            .flexible_space(
                FlexibleSpaceBar::new(div().size_full(), 100.)
                    .collapse_mode(CollapseMode::Parallax),
            )
            .stretch(true);
            NestedScrollView::new("scroll", header)
                .track(&self.0)
                .child(div().flex_none().h(px(1500.)))
        }
    }
    let handle = maui::ScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| View(handle.clone()));
    cx.simulate_resize(size(px(340.), px(500.)));
    frame(cx, 0);
    let scroll = |cx: &mut VisualTestContext, dy: f32| {
        cx.simulate_event(maui::ScrollEvent {
            position: point(px(40.), px(400.)),
            delta: maui::ScrollDelta::Pixels(point(px(0.), px(dy))),
            ..Default::default()
        });
        cx.run_until_parked();
        frame(cx, 1);
    };
    assert_eq!(handle.bounds().top(), px(204.));
    scroll(cx, -130.);
    assert_eq!(handle.bounds().top(), px(104.));
    assert_eq!(handle.offset().y, px(-30.));
    scroll(cx, 130.);
    assert_eq!(handle.bounds().top(), px(204.));
    assert_eq!(handle.offset().y, px(0.));
    scroll(cx, 50.);
    assert!(handle.bounds().top() > px(204.));
    assert_eq!(handle.offset().y, px(0.));
    frame(cx, 120);
    frame(cx, 300);
    assert_eq!(handle.bounds().top(), px(204.));
}

#[maui::test]
fn segment_hints_leave_the_action_clickable(cx: &mut TestAppContext) {
    struct View(usize);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(300.)).child(
                SegmentedButton::new(
                    "period",
                    ["Day", "Week"],
                    self.0,
                    cx.processor(|s, index, _, cx| {
                        s.0 = index;
                        cx.notify();
                    }),
                )
                .descriptions(["Daily view", "Weekly view"]),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View(0));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let [x0, y0, x1, y1] = rect(cx, "Week").unwrap();
    let at = point(px((x0 + x1) as f32 / 2.), px((y0 + y1) as f32 / 2.));
    cx.simulate_mouse_move(at, None, maui::Modifiers::none());
    cx.run_until_parked();
    frame(cx, 560);
    frame(cx, 300);
    assert!(rect(cx, "Weekly view").is_some());
    assert!(rect(cx, "Daily view").is_none());
    cx.simulate_click(at, maui::Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 1));
}

struct DynamicTabs(TabController, Vec<usize>);
impl Render for DynamicTabs {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(
                Tabs::controlled("tabs", ["One", "Two", "Three", "Four", "Five"], &self.0)
                    .disabled(self.1.clone()),
            )
            .child(TabBarView::new("content", &self.0, |i, _, _| i.to_string()))
    }
}
#[maui::test]
fn distant_tab_select_should_animate_like_nearby_select(cx: &mut TestAppContext) {
    let controller = TabController::new(5, 0);
    let (_, cx) = cx.add_window_view(|_, _| DynamicTabs(controller.clone(), vec![]));
    frame(cx, 0);
    cx.update(|w, cx| controller.select(1, w, cx));
    frame(cx, 16);
    let nearby = controller.position();
    assert_ne!(nearby.1, 0.);
    cx.update(|w, cx| controller.jump_to(0, w, cx));
    frame(cx, 16);
    cx.update(|w, cx| controller.select(4, w, cx));
    frame(cx, 16);
    let distant = controller.position();
    assert_ne!(distant.1, 0., "select() finished at the first frame");
}
#[maui::test]
fn changing_enabled_set_should_leave_an_enabled_tab_active(cx: &mut TestAppContext) {
    let events = std::rc::Rc::new(std::cell::RefCell::new(vec![]));
    let seen = events.clone();
    let controller = TabController::new(5, 1).on_change(move |i, _, _| seen.borrow_mut().push(i));
    let (view, cx) = cx.add_window_view(|_, _| DynamicTabs(controller.clone(), vec![]));
    frame(cx, 0);
    assert!(controller.is_enabled(1));
    cx.update(|_, cx| {
        view.update(cx, |s, cx| {
            s.1 = vec![1];
            cx.notify();
        })
    });
    frame(cx, 16);
    frame(cx, 800);
    let selected = controller.index();
    assert!(
        controller.is_enabled(selected),
        "the newly disabled tab remains active"
    );
    assert_eq!(selected, 2);
    for (disabled, expected) in [
        (vec![0, 1, 2, 3, 4], None),
        (vec![0, 1, 3, 4], Some(2)),
        (vec![2, 3, 4], Some(1)),
    ] {
        cx.update(|_, cx| {
            view.update(cx, |s, cx| {
                s.1 = disabled;
                cx.notify()
            })
        });
        frame(cx, 16);
        frame(cx, 800);
        assert_eq!(controller.active_index(), expected);
    }
    assert_eq!(*events.borrow(), [2, 2, 1]);
}

#[maui::test]
fn scaled_calendar_should_not_overlap_weeks(cx: &mut TestAppContext) {
    use maui::{px, size};
    struct Calendar(f32);
    impl Render for Calendar {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let mut theme = material_ui::Theme::light();
            theme.typography.label_large.size *= self.0;
            theme.typography.label_large.line_height *= self.0;
            theme.scope(div().flex().flex_col().items_start().child(DatePicker::new(
                "date",
                Date::new(2026, 12, 15).unwrap(),
                |_, _, _| {},
            )))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Calendar(1.));
    cx.simulate_resize(size(px(390.), px(844.)));
    cx.simulate_accessibility_activation();
    for scale in [1., 2., 2.5] {
        cx.update(|_, cx| {
            root.update(cx, |s, cx| {
                s.0 = scale;
                cx.notify();
            })
        });
        frame(cx, 30);
        let line = scale * 20.;
        let rect = |label: &str, cx: &mut VisualTestContext| {
            cx.update(|w, cx| {
                w.draw(cx).clear(cx);
                let scale = w.scale_factor() as f64;
                let r = w
                    .last_a11y_tree_update()
                    .unwrap()
                    .nodes
                    .iter()
                    .find(|(_, n)| n.label() == Some(label))
                    .unwrap()
                    .1
                    .bounds()
                    .unwrap();
                (r.y0 / scale, r.y1 / scale)
            })
        };
        let a = rect("2026-12-15", cx);
        let b = rect("2026-12-22", cx);
        assert!(
            a.1 - a.0 + 0.01 >= line as f64,
            "target height is less than the computed line height"
        );
        assert!(
            a.1 <= b.0,
            "adjacent rows have overlapping accessible targets"
        );
    }
}

#[maui::test]
fn nested_text_long_press_selects_across_blocks_and_copies(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Paragraphs(String, bool);
    impl Render for Paragraphs {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let owner = cx.weak_entity();
            SelectionArea::new("doc", maui::rgb(0xaaaaff).into())
                .child(div().h(px(36.)).child("Alpha"))
                .child(
                    div()
                        .h(px(36.))
                        .child(div().child(if self.1 { "Updated" } else { "Beta" })),
                )
                .on_change(move |s, cx| {
                    let _ = owner.update(cx, |view, _| view.0 = s.to_string());
                })
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Paragraphs::default());
    cx.simulate_resize(size(px(320.), px(360.)));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    touch(cx, TouchPhase::Started, 2., 8.);
    frame(cx, 800);
    cx.update(|_, cx| assert_eq!(root.read(cx).0, "Alpha"));
    touch(cx, TouchPhase::Moved, 160., 45.);
    touch(cx, TouchPhase::Ended, 160., 45.);
    frame(cx, 0);
    cx.update(|_, cx| assert_eq!(root.read(cx).0, "Alpha\nBeta"));
    let [l, t, r, b] = rect(cx, "Copy").expect("selection toolbar");
    cx.simulate_click(
        point(px((l + r) as f32 / 2.), px((t + b) as f32 / 2.)),
        Default::default(),
    );
    frame(cx, 5);
    cx.update(|_, cx| {
        assert_eq!(
            cx.read_from_clipboard().unwrap().text().as_deref(),
            Some("Alpha\nBeta")
        );
        root.update(cx, |view, cx| {
            view.1 = true;
            cx.notify()
        });
    });
    frame(cx, 16);
    cx.update(|_, cx| assert_eq!(root.read(cx).0, ""));
    assert!(rect(cx, "Copy").is_none());
}

#[maui::test]
fn scrollbar_style_tracks_hover_and_capture(cx: &mut TestAppContext) {
    struct View;
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ScrollbarTheme {
                thickness: Some(5.),
                hovered: Some(ScrollbarStyle {
                    thickness: Some(8.),
                    ..Default::default()
                }),
                dragged: Some(ScrollbarStyle {
                    thickness: Some(10.),
                    ..Default::default()
                }),
                ..Default::default()
            }
            .scope(
                ScrollView::new("scroll")
                    .scrollbar(ScrollbarVisibility::Always)
                    .child(div().h(px(1000.)).flex_none()),
            )
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| View);
    cx.simulate_resize(size(px(300.), px(200.)));
    let check = |cx: &mut VisualTestContext, width: f32| {
        frame(cx, 16);
        cx.update(|w, _| {
            assert!(
                w.painted_quads()
                    .into_iter()
                    .any(|q| q.bounds.size.width.0 / w.scale_factor() == width),
                "missing width {width}"
            )
        });
    };
    check(cx, 5.);
    let edge = point(px(297.), px(12.));
    cx.simulate_mouse_move(edge, None, Default::default());
    check(cx, 8.);
    cx.simulate_mouse_down(edge, maui::MouseButton::Left, Default::default());
    check(cx, 10.);
    cx.simulate_mouse_up(edge, maui::MouseButton::Left, Default::default());
    check(cx, 8.);
    cx.simulate_mouse_move(point(px(120.), px(32.)), None, Default::default());
    check(cx, 5.);
}

#[maui::test]
fn page_switch_preserves_exit_and_reverses_without_duplicate_actions(cx: &mut TestAppContext) {
    use std::{cell::RefCell, rc::Rc};
    struct View(usize, Rc<RefCell<Vec<usize>>>);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let index = self.0;
            PageTransition::new("pages", index, cx, move |s, _| {
                s.1.borrow_mut().push(index);
                Button::new(("action", index), format!("Page {index}")).on_click(|_, _, _| {})
            })
        }
    }
    let rendered = Rc::new(RefCell::new(vec![]));
    let (root, cx) = cx.add_window_view(|_, _| View(0, rendered.clone()));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let switch = |cx: &mut VisualTestContext, index| {
        rendered.borrow_mut().clear();
        cx.update(|_, cx| {
            root.update(cx, |s, cx| {
                s.0 = index;
                cx.notify()
            })
        });
        frame(cx, 16);
        frame(cx, 35);
    };
    switch(cx, 1);
    assert!(rendered.borrow().windows(2).any(|pair| pair == [0, 1]));
    assert!(rect(cx, "Page 0").is_none());
    assert!(rect(cx, "Page 1").is_some());
    switch(cx, 0);
    assert!(rendered.borrow().windows(2).any(|pair| pair == [1, 0]));
    assert!(rect(cx, "Page 1").is_none());
    frame(cx, 800);
    rendered.borrow_mut().clear();
    assert!(rect(cx, "Page 0").is_some());
    assert!(!rendered.borrow().contains(&1));
    cx.platform_window()
        .simulate_preferences_change(maui::SystemPreferences {
            reduce_motion: true,
            ..Default::default()
        });
    cx.run_until_parked();
    switch(cx, 1);
    assert!(!rendered.borrow().contains(&0));
    assert!(rect(cx, "Page 1").is_some());
}

fn click_label(cx: &mut VisualTestContext, label: &str) {
    let [l, t, r, b] = rect(cx, label).unwrap_or_else(|| panic!("missing {label}"));
    cx.simulate_click(
        point(px((l + r) as f32 / 2.), px((t + b) as f32 / 2.)),
        Default::default(),
    );
    frame(cx, 16);
}

#[maui::test]
fn drawer_groups_leave_action_and_destination_indexes_independent(cx: &mut TestAppContext) {
    struct View(usize, usize);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            Drawer::new(
                "drawer",
                ["One", "Two"],
                self.0,
                cx.processor(|s, i, _, cx| {
                    s.0 = i;
                    cx.notify()
                }),
            )
            .section(0, "Personal")
            .divider(1)
            .before(
                1,
                Button::new("add", "Add account").on_click(cx.listener(|s, _, _, _| s.1 += 1)),
            )
            .section(1, "Work")
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View(0, 0));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    click_label(cx, "Add account");
    cx.update(|_, cx| assert_eq!((root.read(cx).0, root.read(cx).1), (0, 1)));
    click_label(cx, "Two");
    cx.update(|_, cx| assert_eq!((root.read(cx).0, root.read(cx).1), (1, 1)));
}

#[maui::test]
fn adaptive_switch_uses_host_even_in_browser(cx: &mut TestAppContext) {
    struct View;
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .child(Switch::adaptive("adaptive", "Adaptive", true, |_, _, _| {}))
                .child(SwitchListTile::adaptive(
                    "tile",
                    "Tile",
                    false,
                    |_, _, _| {},
                ))
                .child(Switch::new("standard", "Standard", true, |_, _, _| {}))
        }
    }
    for (os, count) in [
        (maui::OperatingSystem::Ios, 2),
        (maui::OperatingSystem::Android, 0),
    ] {
        cx.set_platform_info(maui::PlatformInfo {
            os,
            target: maui::PlatformTarget::Web,
        });
        let (_, cx) = cx.add_window_view(|_, _| View);
        frame(cx, 0);
        cx.update(|w, _| {
            let scale = w.scale_factor();
            let apple_tracks = w
                .painted_quads()
                .into_iter()
                .filter(|q| {
                    q.bounds.size.width.0 == scale * 51. && q.bounds.size.height.0 == scale * 31.
                })
                .map(|q| q.bounds.origin.y.0.to_bits())
                .collect::<std::collections::HashSet<_>>()
                .len();
            assert_eq!(apple_tracks, count);
        });
    }
}

#[maui::test]
fn custom_input_decorator_disables_the_entire_control(cx: &mut TestAppContext) {
    struct View(bool, usize);
    impl Render for View {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            InputDecoration {
                label: "Destination".into(),
                ..Default::default()
            }
            .wrap(
                "input",
                Button::new("browse", "Choose folder").on_click(cx.listener(|s, _, _, cx| {
                    s.1 += 1;
                    s.0 = true;
                    cx.notify()
                })),
            )
            .disabled(self.0)
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View(false, 0));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let [l, t, r, b] = rect(cx, "Choose folder").unwrap();
    for _ in 0..2 {
        cx.simulate_click(
            point(px((l + r) as f32 / 2.), px((t + b) as f32 / 2.)),
            Default::default(),
        );
        frame(cx, 20);
    }
    cx.update(|_, cx| assert_eq!(root.read(cx).1, 1));
}

#[maui::test]
fn narrow_large_time_picker_keeps_hour_and_minute_separate(cx: &mut TestAppContext) {
    struct View(TimePickerMode);
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            TimePicker::new("time", Time::new(14, 10, 0, 0).unwrap(), |_, _, _| {})
                .mode(self.0)
                .twelve_hour(true)
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| View(TimePickerMode::Scroll));
    cx.simulate_resize(size(px(280.), px(844.)));
    cx.simulate_accessibility_activation();
    cx.platform_window()
        .simulate_preferences_change(maui::SystemPreferences {
            text_scale: 2.,
            ..Default::default()
        });
    cx.run_until_parked();
    for mode in [
        TimePickerMode::Scroll,
        TimePickerMode::Input,
        TimePickerMode::Dial,
    ] {
        cx.update(|w, cx| {
            assert_eq!(w.system_preferences().text_scale, 2.);
            root.update(cx, |s, cx| {
                s.0 = mode;
                cx.notify()
            })
        });
        frame(cx, 16);
        let (h, m) = if mode == TimePickerMode::Dial {
            ("Hour 02", "Minute 10")
        } else {
            ("Hour", "Minute")
        };
        let hour = rect(cx, h).unwrap_or_else(|| panic!("missing {h} in {mode:?}"));
        let minute = rect(cx, m).unwrap_or_else(|| panic!("missing {m} in {mode:?}"));
        for [l, t, r, b] in [hour, minute] {
            assert!(
                0 <= l && l < r && r <= 280 && 0 <= t && t < b && b <= 844,
                "{mode:?} {hour:?} {minute:?}"
            );
        }
        assert!(hour[3] <= minute[1], "{mode:?} {hour:?} {minute:?}");
    }
}

#[maui::test]
fn compact_dialog_keeps_calendar_columns_and_actions_in_bounds(cx: &mut TestAppContext) {
    cx.set_platform_info(maui::PlatformInfo {
        os: maui::OperatingSystem::Ios,
        target: maui::PlatformTarget::Web,
    });
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(280.), px(724.)));
    cx.simulate_accessibility_activation();
    cx.platform_window()
        .simulate_preferences_change(maui::SystemPreferences {
            text_scale: 2.,
            ..Default::default()
        });
    frame(cx, 0);
    cx.update(|w, cx| {
        DatePicker::show("Pick date", Date::new(2026, 12, 15).unwrap(), w, cx).detach()
    });
    frame(cx, 0);
    frame(cx, 900);
    let mut edge = 0;
    for day in 14..=20 {
        let [l, t, r, b] = rect(cx, &format!("2026-12-{day}")).unwrap();
        assert!(
            l >= edge && l < r && r <= 280 && t < b,
            "day {day} bounds {l},{t},{r},{b} after {edge}"
        );
        edge = r;
    }
    for label in ["Cancel", "OK"] {
        let [l, t, r, b] = rect(cx, label).unwrap();
        assert!(
            l >= 0 && r <= 280 && t >= 0 && b <= 724,
            "{label} bounds {l},{t},{r},{b}"
        );
    }
}

#[maui::test]
fn scoped_state_colors_respect_contrast_at_the_control(cx: &mut TestAppContext) {
    #[derive(maui::IntoElement)]
    struct CheckColor;
    impl RenderOnce for CheckColor {
        fn render(self, w: &mut Window, cx: &mut maui::App) -> impl IntoElement {
            let theme = Theme::current(w, cx);
            let color = theme.colors.primary;
            let actual = w.text_style().color;
            assert_eq!(actual, theme.foreground_on(color, color));
            assert_eq!(actual != color, theme.high_contrast);
            div().size(px(8.))
        }
    }
    struct View;
    impl Render for View {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let theme = Theme::light();
            let bg = theme.colors.primary;
            let colors = WidgetStateProperty::resolve_with(move |_| (bg, bg));
            let make = |id: &'static str| div().id(id).control_style(true).child(CheckColor);
            theme.scope(
                colors.scope(
                    div().child(make("regular")).child(
                        Theme {
                            high_contrast: true,
                            ..theme
                        }
                        .scope(make("local")),
                    ),
                ),
            )
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| View);
    frame(cx, 0);
    cx.platform_window()
        .simulate_preferences_change(maui::SystemPreferences {
            high_contrast: true,
            ..Default::default()
        });
    frame(cx, 20);
}
