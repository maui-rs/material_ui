use material_ui::*;
use maui::{
    Context, TestAppContext, VisualTestContext, Window,
    accesskit::{Action, NodeId},
    div,
    prelude::*,
    px,
};
use std::{
    future::Future,
    pin::Pin,
    task::{Context as TaskContext, Poll, Waker},
    time::Duration,
};
fn poll<T>(f: &mut maui::ui::Presentation<T>) -> Poll<Option<T>> {
    Pin::new(f).poll(&mut TaskContext::from_waker(Waker::noop()))
}
#[derive(Default)]
struct Screen {
    index: i32,
}
impl Render for Screen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(340.))
            .flex()
            .flex_col()
            .child(
                ScrollField::new(
                    "hours",
                    "Hour",
                    0..=23,
                    self.index,
                    cx.processor(|s, n, _, cx| {
                        s.index = n;
                        cx.notify()
                    }),
                )
                .looping(true),
            )
            .child(SplitButton::new(
                "save",
                Button::new("primary", "Save").on_click(|_, _, _| {}),
                IconButton::new("other", "Options", Icon::Down).on_click(|_, _, _| {}),
            ))
            .child(
                ButtonGroup::new("colors")
                    .connected()
                    .button(
                        Button::new("red", "Red")
                            .selected(true)
                            .on_click(|_, _, _| {}),
                    )
                    .button(
                        Button::new("blue", "Blue")
                            .selected(false)
                            .on_click(|_, _, _| {}),
                    ),
            )
    }
}
fn node(cx: &mut VisualTestContext, label: &str) -> Option<NodeId> {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|e| e.0)
    })
}

#[maui::test]
fn accessible_menu_activation_routes_keys_to_the_open_menu(cx: &mut TestAppContext) {
    struct Commands;
    impl Render for Commands {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            MenuBar::new("bar").child(MenuAnchor::new("file", "File").item(SubmenuButton::new(
                "Export",
                [MenuItem::new("PNG", |_, _| {})],
            )))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Commands);
    cx.simulate_accessibility_activation();
    let anchor = node(cx, "File").unwrap();
    cx.simulate_accessibility_action(anchor, Action::Click, None);
    cx.run_until_parked();
    assert!(node(cx, "Export").is_some());
    cx.update(|w, _| assert_eq!(w.last_a11y_tree_update().unwrap().focus, anchor));
    cx.simulate_keystrokes("right");
    assert!(node(cx, "PNG").is_some());
    cx.simulate_keystrokes("escape");
    assert!(node(cx, "PNG").is_none());
    assert!(node(cx, "Export").is_some());
    cx.simulate_keystrokes("escape");
    assert!(node(cx, "Export").is_none());
    cx.update(|w, _| assert_eq!(w.last_a11y_tree_update().unwrap().focus, anchor));
}

#[maui::test]
fn dialog_submits_a_typed_result_and_escape_cancels(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen::default());
    cx.simulate_accessibility_activation();
    let mut first = cx.update(|w, cx| {
        Dialog::confirm("Delete?")
            .confirm_label("Delete")
            .show(w, cx)
    });
    cx.run_until_parked();
    assert!(poll(&mut first).is_pending());
    let target = node(cx, "Delete").unwrap();
    cx.simulate_accessibility_action(target, Action::Click, None);
    cx.run_until_parked();
    assert_eq!(poll(&mut first), Poll::Ready(Some(true)));
    let mut second = cx.update(|w, cx| Dialog::confirm("Again?").show(w, cx));
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(poll(&mut second), Poll::Ready(None));
    assert!(node(cx, "Save").is_some());
}

#[maui::test]
fn picker_edits_a_fresh_draft_and_commits_only_on_confirm(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen::default());
    cx.simulate_accessibility_activation();
    for (action, expected) in [("Cancel", None), ("OK", Some(true))] {
        let mut result = cx.update(|w, cx| {
            Dialog::pick("Options", false, w, cx, |checked, change| {
                Checkbox::new("flag", "Include photos", checked, change)
            })
        });
        cx.run_until_parked();
        let check = node(cx, "Include photos").unwrap();
        cx.simulate_accessibility_action(check, Action::Click, None);
        cx.run_until_parked();
        assert!(poll(&mut result).is_pending());
        let button = node(cx, action).unwrap();
        cx.simulate_accessibility_action(button, Action::Click, None);
        cx.run_until_parked();
        assert_eq!(poll(&mut result), Poll::Ready(expected));
    }
}

#[maui::test]
fn modal_drawer_returns_the_destination_or_none(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen::default());
    cx.simulate_accessibility_activation();
    let show = |w: &mut Window, cx: &mut maui::App| {
        Drawer::show("Folders", w, cx, |select| {
            Drawer::new("folders", ["Inbox", "Sent"], 0, select).icons([
                Badge::new("2").over(Icon::Home),
                Badge::new("").over(Icon::Next),
            ])
        })
    };
    let mut result = cx.update(show);
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.update(|w, cx| w.simulate_next_frame(cx));
    let target = node(cx, "Sent").unwrap();
    cx.simulate_accessibility_action(target, Action::Click, None);
    cx.run_until_parked();
    assert_eq!(poll(&mut result), Poll::Ready(Some(1)));
    let mut result = cx.update(show);
    cx.run_until_parked();
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(poll(&mut result), Poll::Ready(None));
}

#[maui::test]
fn queued_notices_get_a_full_interval_and_clear_cancels(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen::default());
    cx.simulate_accessibility_activation();
    let (mut a, mut b) = cx.update(|w, cx| {
        (
            Snackbar::new("a", "First")
                .timeout(Duration::from_secs(1), |_, _| {})
                .show(w, cx),
            Snackbar::new("b", "Second")
                .timeout(Duration::from_secs(1), |_, _| {})
                .show(w, cx),
        )
    });
    cx.run_until_parked();
    assert!(node(cx, "First").is_some());
    assert!(node(cx, "Second").is_none());
    cx.executor().advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    assert_eq!(poll(&mut a), Poll::Ready(Some(false)));
    assert!(poll(&mut b).is_pending());
    assert!(node(cx, "Second").is_some());
    cx.update(|w, _| w.clear_notices());
    assert_eq!(poll(&mut b), Poll::Ready(None));
}
#[maui::test]
fn wheel_keyboard_accessibility_and_button_semantics(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Screen::default());
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab down");
    cx.update(|_, cx| assert_eq!(root.read(cx).index, 23));
    let target = node(cx, "Hour").unwrap();
    cx.simulate_accessibility_action(target, Action::Increment, None);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).index, 0));
    for name in ["Save", "Options", "Red", "Blue"] {
        assert!(node(cx, name).is_some());
    }
    let id = node(cx, "Red").unwrap();
    cx.update(|w, _| {
        assert_eq!(
            w.last_a11y_tree_update()
                .unwrap()
                .nodes
                .iter()
                .find(|n| n.0 == id)
                .unwrap()
                .1
                .toggled(),
            Some(maui::Toggled::True)
        )
    });
}

#[test]
fn shape_library_and_springs_are_finite() {
    assert_eq!(Shape::ALL.len(), 35);
    for (a, b) in Shape::ALL.iter().zip(Shape::ALL.iter().cycle().skip(1)) {
        let points = a.contour().vertices();
        assert!(
            points
                .iter()
                .flatten()
                .all(|v| (-0.00001..=1.00001).contains(v)),
            "{a:?}"
        );
        let m = a.contour().morph_to(b.contour());
        for p in [0., 0.5, 1., 1.08] {
            assert!(m.at(p).flatten().all(f32::is_finite));
        }
    }
    let scheme = MotionScheme::expressive();
    assert!((scheme.fast_spatial.canonical().1 - 0.6).abs() < 0.0001);
    assert!(scheme.effects.canonical().1 >= 0.999);
    assert!(
        scheme
            .fast_spatial
            .step(maui::SpringState::default(), 1., 0.14)
            .position
            > 1.
    );
    assert!(
        scheme
            .fast_effects
            .step(maui::SpringState::default(), 1., 0.14)
            .position
            <= 1.
    );
}
#[test]
fn typography_and_hct_palettes() {
    let t = Theme::light();
    assert!(t.emphasized.label_large.weight.0 > t.typography.label_large.weight.0);
    for style in [
        PaletteStyle::TonalSpot,
        PaletteStyle::Expressive,
        PaletteStyle::Vibrant,
        PaletteStyle::Neutral,
        PaletteStyle::Cmf,
    ] {
        let mut p = Palette::new(maui::rgb(0xa33f82));
        p.style = style;
        let themes = Themes::from_palette(p);
        assert_ne!(themes.light.colors.surface, themes.dark.colors.surface);
    }
    let p = Palette::new(maui::rgb(0x234567)).with_secondary(maui::rgb(0xff4400));
    assert_ne!(p.resolve(true).primary, p.resolve(false).primary);
}

#[maui::test]
fn nested_routes_reject_stale_completions_and_restore_the_page(cx: &mut TestAppContext) {
    use std::{cell::RefCell, rc::Rc};
    let (_, cx) = cx.add_window_view(|_, _| Screen::default());
    cx.simulate_accessibility_activation();
    let captured = Rc::new(RefCell::new(None));
    let capture = captured.clone();
    let mut route = cx.update(|w, cx| {
        Navigator::push("Profile", w, cx, move |reply, _, _| {
            capture.replace(Some(reply));
            Scaffold::new().child(Button::new("edit", "Edit").on_click(|_, _, _| {}))
        })
    });
    cx.run_until_parked();
    assert!(node(cx, "Edit").is_some());
    let mut top = cx.update(|w, cx| Dialog::confirm("Discard changes?").show(w, cx));
    cx.run_until_parked();
    let response = captured.borrow().clone().unwrap();
    cx.update(|w, _| assert!(!response.finish(0, w)));
    assert!(node(cx, "Edit").is_none());
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert_eq!(poll(&mut top), Poll::Ready(None));
    assert!(node(cx, "Edit").is_some());
    cx.update(|w, _| {
        assert!(response.finish(42, w));
        assert!(!response.dismiss(w));
    });
    assert_eq!(poll(&mut route), Poll::Ready(Some(42)));
    cx.run_until_parked();
    assert!(node(cx, "Save").is_some());
}

#[maui::test]
fn chips_toolbar_and_fab_menu_keep_independent_actions(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Actions {
        flag: bool,
        value: usize,
    }
    impl Render for Actions {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .size_full()
                .child(
                    InputChip::new("guest", "Ivy")
                        .on_click(cx.listener(|s, _, _, _| s.value = 1))
                        .on_remove(cx.listener(|s, _, _, _| s.value = 2)),
                )
                .child(FilterChip::new(
                    "filter",
                    "Today",
                    self.flag,
                    cx.processor(|s, v, _, cx| {
                        s.flag = v;
                        cx.notify()
                    }),
                ))
                .child(
                    FloatingToolbar::new("tools", "Format")
                        .vertical()
                        .expanded(self.flag)
                        .leading(IconButton::new("edit", "Edit", Icon::Edit).on_click(|_, _, _| {}))
                        .child(IconButton::new("keep", "Keep", Icon::Star).on_click(|_, _, _| {})),
                )
                .child(FabMenu::new("add", "Create", Icon::Add).item(
                    "Document",
                    Icon::Edit,
                    cx.listener(|s, _, _, cx| {
                        s.value += 2;
                        cx.notify()
                    }),
                ))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Actions::default());
    cx.simulate_accessibility_activation();
    let click = |cx: &mut VisualTestContext, name: &str| {
        let id = node(cx, name).unwrap_or_else(|| panic!("missing {name}"));
        cx.simulate_accessibility_action(id, Action::Click, None);
        cx.run_until_parked();
    };
    assert!(node(cx, "Edit").is_none());
    click(cx, "Remove Ivy");
    cx.update(|_, cx| assert_eq!(root.read(cx).value, 2));
    click(cx, "Today");
    assert!(node(cx, "Edit").is_some());
    click(cx, "Create");
    click(cx, "Document");
    assert!(node(cx, "Document").is_none());
    cx.update(|_, cx| assert_eq!(root.read(cx).value, 4));
}

struct Clock(Time, TimePickerMode);
impl Render for Clock {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        TimePicker::new(
            "clock",
            self.0,
            cx.processor(|s, v, _, cx| {
                s.0 = v;
                cx.notify()
            }),
        )
        .mode(self.1)
    }
}
#[maui::test]
fn editing_time_commits_on_blur_and_escape_discards_the_draft(cx: &mut TestAppContext) {
    let (root, cx) =
        cx.add_window_view(|_, _| Clock(Time::new(13, 4, 26, 1).unwrap(), TimePickerMode::Input));
    cx.update(|w, _| w.activate_window());
    cx.run_until_parked();
    cx.simulate_keystrokes("tab ctrl-a");
    cx.simulate_input("21");
    cx.simulate_keystrokes("tab");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, Time::new(21, 4, 26, 1).unwrap()));
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("39");
    cx.simulate_keystrokes("escape shift-tab");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, Time::new(21, 4, 26, 1).unwrap()));
}

#[maui::test]
fn dial_drag_maps_both_hour_rings_and_steps_minutes(cx: &mut TestAppContext) {
    use maui::{Modifiers, MouseButton, point};
    let (root, cx) =
        cx.add_window_view(|_, _| Clock(Time::new(4, 25, 23, 0).unwrap(), TimePickerMode::Dial));
    cx.simulate_accessibility_activation();
    let (center, r) = bounds_of(cx, "Hour");
    let outer = center + point(px(r - 24.), px(0.));
    let inner = center + point(px(r * 0.5), px(0.));
    cx.simulate_mouse_down(outer, MouseButton::Left, Modifiers::none());
    cx.update(|_, cx| assert_eq!(root.read(cx).0.hour(), 3));
    cx.simulate_mouse_move(inner, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(inner, MouseButton::Left, Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0.hour(), 15));
    let minutes = node(cx, "Minute").unwrap();
    cx.simulate_accessibility_action(minutes, Action::Increment, None);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, Time::new(15, 26, 23, 0).unwrap()));
}

#[maui::test]
fn carousel_only_builds_visible_items(cx: &mut TestAppContext) {
    use std::{cell::RefCell, rc::Rc};
    #[derive(Default)]
    struct Catalog {
        visible: Rc<RefCell<Vec<usize>>>,
    }
    impl Render for Catalog {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.visible.borrow_mut().clear();
            let seen = self.visible.clone();
            Carousel::new(
                "carousel",
                "Albums",
                100_000,
                99_999,
                move |i, _, _| {
                    seen.borrow_mut().push(i);
                    i.to_string()
                },
                |_, _, _| {},
            )
            .layout(CarouselLayout::MultiBrowse)
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Catalog::default());
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert_eq!(*view.read(cx).visible.borrow(), [99_997, 99_998, 99_999]);
    });
}

fn bounds_of(cx: &mut VisualTestContext, label: &str) -> (maui::Point<maui::Pixels>, f32) {
    use maui::point;
    let id = node(cx, label).unwrap();
    cx.update(|w, _| {
        let bounds = w
            .last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|n| n.0 == id)
            .unwrap()
            .1
            .bounds()
            .unwrap();
        let scale = w.scale_factor();
        (
            point(
                px((bounds.x0 + bounds.x1) as f32 / 2. / scale),
                px((bounds.y0 + bounds.y1) as f32 / 2. / scale),
            ),
            (bounds.x1 - bounds.x0) as f32 / 2. / scale,
        )
    })
}

#[maui::test]
fn touch_dial_only_advances_on_release(cx: &mut TestAppContext) {
    use maui::{TouchPhase, point};
    let (root, cx) =
        cx.add_window_view(|_, _| Clock(Time::new(5, 7, 0, 0).unwrap(), TimePickerMode::Dial));
    cx.simulate_accessibility_activation();
    let (center, r) = bounds_of(cx, "Hour");
    let outer = center + point(px(r - 24.), px(0.));
    let inner = center + point(px(0.), px(r * 0.5));
    let touch = |cx: &mut VisualTestContext, phase, position| {
        cx.simulate_event(maui::TouchEvent {
            id: maui::TouchId(1),
            phase,
            position,
            ..Default::default()
        });
        cx.run_until_parked();
    };
    touch(cx, TouchPhase::Started, outer);
    touch(cx, TouchPhase::Moved, inner);
    touch(cx, TouchPhase::Cancelled, inner);
    assert!(node(cx, "Hour").is_some());
    touch(cx, TouchPhase::Started, outer);
    touch(cx, TouchPhase::Moved, inner);
    touch(cx, TouchPhase::Ended, inner);
    assert!(node(cx, "Minute").is_some());
    cx.update(|_, cx| assert_eq!(root.read(cx).0, Time::new(18, 7, 0, 0).unwrap()));
}

#[maui::test]
fn named_options_wrap_and_support_clicking_the_neighbours(cx: &mut TestAppContext) {
    use std::rc::Rc;
    struct Units(usize, Rc<[maui::SharedString]>);
    impl Render for Units {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div().w(px(160.)).child(
                ScrollField::from_options(
                    "unit",
                    "Unit",
                    self.1.clone(),
                    self.0,
                    cx.processor(|s, i, _, cx| {
                        s.0 = i;
                        cx.notify()
                    }),
                )
                .unwrap()
                .looping(true),
            )
        }
    }
    let (root, cx) =
        cx.add_window_view(|_, _| Units(0, ["cm".into(), "m".into(), "km".into()].into()));
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab down");
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 2));
    cx.executor().advance_clock(Duration::from_secs(1));
    let (center, _) = bounds_of(cx, "Unit");
    cx.simulate_click(
        center + maui::point(px(0.), px(42.)),
        maui::Modifiers::none(),
    );
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 0));
}

#[maui::test]
fn button_state_tracks_pointer_and_keyboard_activation(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};
    #[derive(Default)]
    struct States(Rc<Cell<ButtonState>>);
    impl Render for States {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let last = self.0.clone();
            Button::new("button", "Activate")
                .on_click(|_, _, _| {})
                .resolve_colors(move |s| {
                    last.set(s);
                    (maui::white(), maui::black())
                })
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| States::default());
    cx.simulate_accessibility_activation();
    let (center, _) = bounds_of(cx, "Activate");
    let sample = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| {
            w.draw(cx).clear(cx);
            root.read(cx).0.get().input
        })
    };
    cx.simulate_mouse_down(center, maui::MouseButton::Left, maui::Modifiers::none());
    assert!(sample(cx).pressed);
    cx.simulate_mouse_up(center, maui::MouseButton::Left, maui::Modifiers::none());
    assert!(!sample(cx).pressed);
    cx.simulate_keystrokes("tab space");
    let state = sample(cx);
    assert!(state.focused && state.pressed);
    cx.simulate_event(maui::KeyUpEvent {
        keystroke: maui::Keystroke::parse("space").unwrap(),
    });
    assert!(!sample(cx).pressed);
}
