use material_ui::*;
use maui::{
    Context, Modifiers, MouseButton, SystemPreferences, TestAppContext, VisualTestContext, Window,
    div, point, prelude::*, px, size, ui,
};
use std::time::Duration;

struct Screen;
impl Render for Screen {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Button::new("opener", "Open").on_click(|_, _, _| {})
    }
}

fn frame(cx: &mut VisualTestContext, ms: u64) {
    cx.executor().advance_clock(Duration::from_millis(ms));
    cx.update(|w, cx| {
        w.simulate_next_frame(cx);
        w.draw(cx).clear(cx);
    });
    cx.run_until_parked();
}

fn open_sheet(cx: &mut VisualTestContext, motion: MotionScheme) {
    cx.update(|w, cx| {
        BottomSheet::show(w, cx, move |reply: ui::Response<()>, _, _| {
            BottomSheet::new("sheet", "Actions", move |w, _| {
                reply.dismiss(w);
            })
            .motion(motion)
            .detents([0.4, 0.8])
            .child(Button::new("item", "Item").on_click(|_, _, _| {}))
        })
        .detach()
    });
    frame(cx, 0);
}

fn position(cx: &mut VisualTestContext, label: &str) -> Option<(f32, f32)> {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        let scale = w.scale_factor();
        let (_, n) = w
            .last_a11y_tree_update()?
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))?;
        let b = n.bounds()?;
        Some((b.x0 as f32 / scale, b.y0 as f32 / scale))
    })
}

fn sheet_y(cx: &mut VisualTestContext) -> f32 {
    position(cx, "Item").unwrap().1
}

#[maui::test]
fn sheet_slides_both_ways_and_restores_focus(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(400.), px(800.)));
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab");
    let opener = cx.update(|w, cx| w.focused(cx).unwrap());
    open_sheet(cx, MotionScheme::expressive());
    let start = sheet_y(cx);
    frame(cx, 90);
    let entering = sheet_y(cx);
    frame(cx, 900);
    let shown = sheet_y(cx);
    assert!(
        start >= 800. && start > entering && entering > shown && shown < 540.,
        "{start} {entering} {shown}"
    );
    cx.simulate_keystrokes("escape");
    frame(cx, 0);
    assert_eq!(sheet_y(cx), shown);
    frame(cx, 80);
    let exiting = sheet_y(cx);
    assert!(shown < exiting && exiting < start, "{exiting}");
    frame(cx, 900);
    assert!(position(cx, "Actions").is_none());
    cx.update(|w, _| {
        assert!(opener.is_focused(w));
        assert!(!w.dismiss_presented());
    });
}

#[maui::test]
fn sheet_drag_keeps_release_position_then_springs_to_the_detent(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(400.), px(800.)));
    cx.simulate_accessibility_activation();
    open_sheet(cx, MotionScheme::expressive());
    frame(cx, 1000);
    let low = sheet_y(cx);
    let at = |dy: f32| point(px(200.), px(500. - dy));
    cx.simulate_mouse_down(at(0.), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at(210.), MouseButton::Left, Modifiers::none());
    let held = sheet_y(cx);
    assert!((low - held - 210.).abs() < 1., "{held} {low}");
    cx.simulate_mouse_up(at(210.), MouseButton::Left, Modifiers::none());
    frame(cx, 0);
    assert_eq!(sheet_y(cx), held);
    frame(cx, 70);
    let settling = sheet_y(cx);
    frame(cx, 900);
    let high = sheet_y(cx);
    assert!(held > settling && settling > high);
    assert!((low - high - 320.).abs() < 1.);
}

#[maui::test]
fn leading_drawer_reverses_on_dismiss_and_respects_rtl(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(420.), px(720.)));
    cx.simulate_accessibility_activation();
    for rtl in [false, true] {
        cx.platform_window()
            .simulate_preferences_change(SystemPreferences {
                right_to_left: rtl,
                ..Default::default()
            });
        cx.update(|w, cx| {
            Drawer::show("Folders", w, cx, |select| {
                Drawer::new("folders", ["Inbox", "Sent"], 0, select)
            })
            .detach()
        });
        frame(cx, 0);
        let x = |cx: &mut VisualTestContext| position(cx, "Sent").unwrap().0;
        let start = x(cx);
        frame(cx, 120);
        let moving = x(cx);
        assert!(
            if rtl { moving < start } else { moving > start },
            "{rtl} {start} {moving}"
        );
        cx.update(|w, _| assert!(w.dismiss_presented()));
        frame(cx, 0);
        assert_eq!(x(cx), moving);
        frame(cx, 120);
        let leaving = x(cx);
        assert!(if rtl {
            leaving > moving
        } else {
            leaving < moving
        });
        frame(cx, 900);
        assert!(position(cx, "Folders").is_none());
    }
}

#[maui::test]
fn explicit_motion_and_reduced_motion_have_predictable_precedence(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(400.), px(800.)));
    cx.simulate_accessibility_activation();
    open_sheet(cx, MotionScheme::fade());
    let rest = sheet_y(cx);
    frame(cx, 90);
    assert_eq!(sheet_y(cx), rest);
    cx.update(|w, _| assert!(w.dismiss_presented()));
    frame(cx, 0);
    frame(cx, 1000);
    let custom = MotionScheme {
        surface: SurfaceTransition::FadeSlide { distance: 0.5 },
        slow_spatial: maui::SpringConfig::new(100., 20., 1.),
        ..MotionScheme::standard()
    };
    open_sheet(cx, custom);
    assert!((sheet_y(cx) - rest - 160.).abs() < 1.);
    frame(cx, 100);
    let y = sheet_y(cx);
    assert!(y > rest + 100. && y < rest + 150., "{y}");
    cx.platform_window()
        .simulate_preferences_change(SystemPreferences {
            reduce_motion: true,
            ..Default::default()
        });
    frame(cx, 0);
    assert_eq!(sheet_y(cx), rest);
    cx.update(|w, _| assert!(w.dismiss_presented()));
    frame(cx, 0);
    assert!(position(cx, "Actions").is_none());
    open_sheet(cx, custom);
    assert_eq!(sheet_y(cx), rest);
}

#[derive(Default)]
struct Bars {
    index: usize,
    favorite: bool,
    motion: Option<MotionScheme>,
}

impl Render for Bars {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let nav = NavigationBar::new(
            "bottom",
            ["One", "Places", "Messages"],
            self.index,
            cx.processor(|s, index, _, cx| {
                s.index = index;
                cx.notify()
            }),
        )
        .icons([Icon::Home, Icon::Clock, Icon::Star]);
        let nav = if let Some(motion) = self.motion {
            nav.motion(motion)
        } else {
            nav
        };
        div()
            .flex()
            .flex_col()
            .w_full()
            .child(
                NavigationBarTheme {
                    indicator: Some(maui::red()),
                    ..Default::default()
                }
                .scope(nav),
            )
            .child(
                BottomAppBar::new().child(
                    IconButton::new("like", "Like", Icon::Star)
                        .selected_icon(Icon::Check)
                        .selected(self.favorite)
                        .on_click(cx.listener(|s, _, _, cx| {
                            s.favorite ^= true;
                            cx.notify()
                        })),
                ),
            )
    }
}

fn indicator(cx: &mut VisualTestContext) -> (f32, f32) {
    cx.update(|w, _| {
        let quads = w.painted_quads();
        let pill = quads
            .iter()
            .find(|q| q.background.as_solid() == Some(maui::red()))
            .expect("selected pill");
        (
            pill.bounds.center().x.0 / w.scale_factor(),
            pill.bounds.size.width.0 / w.scale_factor(),
        )
    })
}

#[maui::test]
fn navigation_uses_measured_widths_and_retargets_from_current_frame(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Bars::default());
    cx.simulate_resize(size(px(400.), px(420.)));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let (first, width) = indicator(cx);
    assert_eq!(width, 56.);
    let choose = |cx: &mut VisualTestContext, i| {
        cx.update(|_, cx| {
            root.update(cx, |s, cx| {
                s.index = i;
                cx.notify()
            })
        });
        frame(cx, 0);
    };
    choose(cx, 2);
    assert_eq!(indicator(cx).0, first);
    frame(cx, 75);
    let interrupted = indicator(cx).0;
    assert!(interrupted > first + 10.);
    choose(cx, 0);
    assert_eq!(indicator(cx).0, interrupted);
    frame(cx, 750);
    assert!((indicator(cx).0 - first).abs() <= 1.);
    choose(cx, 2);
    frame(cx, 750);
    assert!(indicator(cx).0 > interrupted + 10.);
    cx.simulate_resize(size(px(760.), px(420.)));
    frame(cx, 0);
    frame(cx, 800);
    let (center, width) = indicator(cx);
    let left = position(cx, "Messages").unwrap().0;
    assert!(
        width > 56. && (center - left - width / 2.).abs() <= 3.,
        "{center} {width} {left}"
    );
}

#[maui::test]
fn bottom_bar_and_toggle_animate_without_moving_the_hit_target(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Bars::default());
    cx.simulate_resize(size(px(400.), px(420.)));
    cx.simulate_accessibility_activation();
    frame(cx, 0);
    let entering = position(cx, "Like").unwrap().1;
    frame(cx, 90);
    let middle = position(cx, "Like").unwrap().1;
    frame(cx, 900);
    let (x, y) = position(cx, "Like").unwrap();
    assert!(entering > middle && middle > y, "{entering} {middle} {y}");
    let fill_alpha = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| {
            let selected = Theme::current(w, cx).colors.inverse_surface;
            w.painted_quads()
                .into_iter()
                .filter_map(|q| {
                    let color = q.background.as_solid()?;
                    (color.l == selected.l && color.h == selected.h && color.s == selected.s)
                        .then_some(color.a)
                })
                .fold(0., f32::max)
        })
    };
    assert_eq!(fill_alpha(cx), 0.);
    cx.simulate_click(point(px(x + 20.), px(y + 20.)), Modifiers::none());
    frame(cx, 0);
    cx.simulate_mouse_move(point(px(350.), px(350.)), None, Modifiers::none());
    frame(cx, 50);
    let alpha = fill_alpha(cx);
    assert!(alpha > 0. && alpha < 1., "{alpha}");
    assert_eq!(position(cx, "Like"), Some((x, y)));
    frame(cx, 600);
    assert_eq!(fill_alpha(cx), 1.);
}

#[maui::test]
fn system_locale_resolution_is_opt_in_and_still_overridable(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.platform_window()
        .simulate_preferences_change(SystemPreferences::from_locale(Some("zh-CN".into())));
    cx.run_until_parked();
    cx.update(|w, cx| {
        assert_eq!(MaterialStrings::current(w, cx), &MaterialStrings::ENGLISH);
        Localizations::default().install(cx);
        assert_eq!(MaterialStrings::current(w, cx), &MaterialStrings::CHINESE);
    });
}

#[maui::test]
fn a_drag_takes_over_an_unfinished_entrance(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(400.), px(800.)));
    cx.simulate_accessibility_activation();
    open_sheet(cx, MotionScheme::expressive());
    frame(cx, 100);
    let first = sheet_y(cx);
    let at = |dy: f32| point(px(180.), px(first - 15. - dy));
    cx.simulate_mouse_down(at(0.), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at(26.), MouseButton::Left, Modifiers::none());
    frame(cx, 80);
    let held = sheet_y(cx);
    assert!((first - held - 26.).abs() < 1., "{first} {held}");
    cx.simulate_mouse_up(at(26.), MouseButton::Left, Modifiers::none());
    frame(cx, 0);
    assert_eq!(sheet_y(cx), held);
    frame(cx, 1000);
    assert!((sheet_y(cx) - 516.).abs() <= 1.);
}

#[maui::test]
fn scaled_and_faded_indicators_can_be_selected_per_bar(cx: &mut TestAppContext) {
    for (motion, scaled) in [
        (MotionScheme::standard(), true),
        (MotionScheme::fade(), false),
    ] {
        let (root, cx) = cx.add_window_view(|_, _| Bars {
            motion: Some(motion),
            ..Default::default()
        });
        cx.simulate_resize(size(px(400.), px(420.)));
        frame(cx, 0);
        cx.update(|_, cx| {
            root.update(cx, |s, cx| {
                s.index = 2;
                cx.notify()
            })
        });
        frame(cx, 0);
        frame(cx, 50);
        cx.update(|w, _| {
            let widths: Vec<_> = w
                .painted_quads()
                .iter()
                .filter_map(|q| {
                    let color = q.background.as_solid()?;
                    (color.h == 0. && color.s == 1. && color.a > 0. && color.a < 1.)
                        .then_some(q.bounds.size.width.0 / w.scale_factor())
                })
                .collect();
            assert!(!widths.is_empty());
            assert_eq!(widths.iter().all(|width| *width < 56.), scaled);
        });
    }
}

struct Scrolling {
    handle: maui::ScrollHandle,
    mode: ScrollbarVisibility,
    presses: u32,
}

impl Render for Scrolling {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ScrollView::new("feed")
            .track(&self.handle)
            .scrollbar(self.mode)
            .child(
                div()
                    .id("row")
                    .on_click(cx.listener(|s, _, _, _| s.presses += 1))
                    .w_full()
                    .h(px(1200.))
                    .flex_none(),
            )
    }
}

fn thumb_alpha(cx: &mut VisualTestContext) -> f32 {
    cx.update(|w, _| {
        w.painted_quads()
            .into_iter()
            .filter(|q| q.bounds.size.width.0 / w.scale_factor() == 5.)
            .filter_map(|q| q.background.as_solid())
            .map(|color| color.a)
            .fold(0., f32::max)
    })
}

#[maui::test]
fn scrollbar_fades_only_after_the_last_scroll_and_wakes_at_the_edge(cx: &mut TestAppContext) {
    let handle = maui::ScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| Scrolling {
        handle: handle.clone(),
        mode: ScrollbarVisibility::Auto,
        presses: 0,
    });
    cx.simulate_resize(size(px(300.), px(300.)));
    frame(cx, 0);
    assert_eq!(thumb_alpha(cx), 0.);
    handle.set_offset(point(px(0.), px(-120.)));
    frame(cx, 0);
    let full = thumb_alpha(cx);
    assert!(full > 0.);
    frame(cx, 600);
    handle.set_offset(point(px(0.), px(-220.)));
    frame(cx, 0);
    frame(cx, 520);
    assert_eq!(thumb_alpha(cx), full);
    frame(cx, 230);
    let fading = thumb_alpha(cx);
    assert!(fading > 0. && fading < full, "{fading}");
    handle.set_offset(point(px(0.), px(-200.)));
    frame(cx, 0);
    assert_eq!(thumb_alpha(cx), full);
    cx.executor().advance_clock(Duration::from_millis(900));
    cx.run_until_parked();
    // The virtual clock runs the timer. Deliver the display frame it requested.
    cx.update(|w, cx| assert!(w.simulate_next_frame(cx) > 0, "idle fade never woke up"));
    cx.run_until_parked();
    assert_eq!(thumb_alpha(cx), 0.);
    let edge = point(px(298.), px(72.));
    cx.simulate_mouse_move(edge, None, Modifiers::none());
    frame(cx, 0);
    assert_eq!(thumb_alpha(cx), full);
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
    frame(cx, 1000);
    assert_eq!(thumb_alpha(cx), full);
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
    frame(cx, 1000);
    assert_eq!(thumb_alpha(cx), 0.);
}

#[maui::test]
fn scrollbar_policies_and_reduced_motion_keep_edge_controls_usable(cx: &mut TestAppContext) {
    let handle = maui::ScrollHandle::new();
    let (root, cx) = cx.add_window_view(|_, _| Scrolling {
        handle: handle.clone(),
        mode: ScrollbarVisibility::Always,
        presses: 0,
    });
    cx.simulate_resize(size(px(300.), px(300.)));
    frame(cx, 1000);
    assert!(thumb_alpha(cx) > 0.);
    let policy = |cx: &mut VisualTestContext, mode| {
        cx.update(|_, cx| {
            root.update(cx, |s, cx| {
                s.mode = mode;
                cx.notify()
            })
        });
        frame(cx, 0);
    };
    policy(cx, ScrollbarVisibility::Hidden);
    handle.set_offset(point(px(0.), px(-120.)));
    frame(cx, 0);
    assert_eq!(thumb_alpha(cx), 0.);
    policy(cx, ScrollbarVisibility::System);
    frame(cx, 1000);
    let auto_hide = cx.update(|_, cx| cx.should_auto_hide_scrollbars());
    assert_eq!(thumb_alpha(cx) == 0., auto_hide);
    policy(cx, ScrollbarVisibility::Auto);
    cx.platform_window()
        .simulate_preferences_change(SystemPreferences {
            reduce_motion: true,
            ..Default::default()
        });
    handle.set_offset(point(px(0.), px(-140.)));
    frame(cx, 0);
    assert!(thumb_alpha(cx) > 0.);
    frame(cx, 660);
    assert_eq!(thumb_alpha(cx), 0.);
    let edge = point(px(298.), px(215.));
    cx.simulate_mouse_down(edge, MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(edge, MouseButton::Left, Modifiers::none());
    cx.update(|_, cx| assert_eq!(root.read(cx).presses, 1));
    assert_eq!(handle.offset().y, px(-140.));
}

#[maui::test]
fn expansion_moves_following_content_in_both_directions(cx: &mut TestAppContext) {
    struct Sections {
        expanded: bool,
        height: f32,
    }
    impl Render for Sections {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w_full()
                .child(
                    ExpansionTile::new("tile", "Details", self.expanded, |_, _, _| {})
                        .child(div().h(px(self.height))),
                )
                .child(Button::new("next", "Next").on_click(|_, _, _| {}))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Sections {
        expanded: false,
        height: 120.,
    });
    cx.simulate_accessibility_activation();
    let set = |cx: &mut VisualTestContext, expanded, height| {
        cx.update(|_, cx| {
            root.update(cx, |s, cx| {
                s.expanded = expanded;
                s.height = height;
                cx.notify()
            })
        });
        frame(cx, 0);
    };
    let y = |cx: &mut VisualTestContext| position(cx, "Next").unwrap().1;
    let collapsed = y(cx);
    set(cx, true, 120.);
    assert_eq!(y(cx), collapsed);
    frame(cx, 70);
    let halfway = y(cx);
    frame(cx, 800);
    let expanded = y(cx);
    assert_eq!(expanded - collapsed, 120.);
    assert!(
        collapsed < halfway && halfway < expanded,
        "{collapsed} {halfway} {expanded}"
    );
    set(cx, true, 180.);
    assert_eq!(y(cx) - collapsed, 180.);
    set(cx, false, 180.);
    frame(cx, 70);
    let closing = y(cx);
    assert!(closing > collapsed && closing < collapsed + 180.);
    set(cx, true, 180.);
    assert_eq!(y(cx), closing);
    frame(cx, 900);
    assert_eq!(y(cx) - collapsed, 180.);
}

#[maui::test]
fn notice_waits_for_previous_exit_and_gets_its_own_timeout(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_accessibility_activation();
    cx.update(|w, cx| {
        for label in ["Saved", "Uploaded"] {
            Snackbar::new(label, label)
                .timeout(Duration::from_millis(1000), |_, _| {})
                .show(w, cx)
                .detach();
        }
    });
    frame(cx, 0);
    let start = position(cx, "Saved").unwrap().1;
    frame(cx, 500);
    let rest = position(cx, "Saved").unwrap().1;
    assert!(rest < start);
    frame(cx, 500);
    frame(cx, 60);
    let leaving = position(cx, "Saved").unwrap().1;
    assert!(leaving > rest && leaving < start);
    assert!(position(cx, "Uploaded").is_none());
    frame(cx, 500);
    assert!(position(cx, "Saved").is_none());
    assert!(position(cx, "Uploaded").is_some());
    frame(cx, 850);
    assert_eq!(position(cx, "Uploaded").unwrap().1, rest);
    cx.update(|w, _| w.clear_notices());
    frame(cx, 0);
    assert!(position(cx, "Uploaded").is_none());
}

#[maui::test]
fn dialogs_and_routes_keep_an_exit_frame_but_pop_only_once(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_accessibility_activation();
    cx.update(|w, cx| {
        Navigator::push::<(), _>("Editor", w, cx, |_, _, _| {
            Button::new("edit", "Edit").on_click(|_, _, _| {})
        })
        .detach()
    });
    frame(cx, 0);
    frame(cx, 800);
    let x = position(cx, "Edit").unwrap().0;
    cx.update(|w, cx| Dialog::confirm("Discard?").show(w, cx).detach());
    frame(cx, 0);
    frame(cx, 800);
    let y = position(cx, "Cancel").unwrap().1;
    cx.simulate_keystrokes("escape");
    frame(cx, 0);
    frame(cx, 60);
    assert!(position(cx, "Cancel").unwrap().1 > y);
    frame(cx, 650);
    assert!(position(cx, "Cancel").is_none());
    cx.update(|w, _| {
        assert!(Navigator::pop(w));
        assert_eq!(Navigator::depth(w), 0);
        assert!(!Navigator::pop(w));
    });
    frame(cx, 0);
    frame(cx, 60);
    assert!(position(cx, "Edit").unwrap().0 > x);
    frame(cx, 650);
    assert!(position(cx, "Edit").is_none());
}

#[maui::test]
fn changing_tabs_moves_one_indicator_across_the_strip(cx: &mut TestAppContext) {
    struct Strip(usize);
    impl Render for Strip {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Tabs::new("tabs", ["A", "B", "C"], self.0, |_, _, _| {})
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Strip(0));
    cx.simulate_resize(size(px(360.), px(300.)));
    frame(cx, 0);
    frame(cx, 900);
    let x = |cx: &mut VisualTestContext| {
        cx.update(|w, cx| {
            let primary = Theme::current(w, cx).colors.primary;
            let line = w
                .painted_quads()
                .into_iter()
                .find(|q| {
                    q.background.as_solid() == Some(primary)
                        && q.bounds.size.height.0 / w.scale_factor() == 3.
                })
                .expect("tab indicator");
            line.bounds.center().x.0 / w.scale_factor()
        })
    };
    let first = x(cx);
    cx.update(|_, cx| {
        root.update(cx, |s, cx| {
            s.0 = 2;
            cx.notify()
        })
    });
    frame(cx, 0);
    assert_eq!(x(cx), first);
    frame(cx, 75);
    let middle = x(cx);
    frame(cx, 700);
    assert!(first < middle && middle < x(cx));
}

#[maui::test]
fn virtual_scrollbar_reschedules_its_own_idle_frame_after_a_wheel_event(cx: &mut TestAppContext) {
    struct Rows(maui::UniformListScrollHandle);
    impl Render for Rows {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            ListView::new("rows", 5000, |_, _, _| div().h(px(50.))).track(&self.0)
        }
    }
    let handle = maui::UniformListScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| Rows(handle.clone()));
    cx.simulate_resize(size(px(300.), px(300.)));
    frame(cx, 0);
    assert_eq!(thumb_alpha(cx), 0.);
    handle.scroll_to_item(32, maui::ScrollStrategy::Top);
    frame(cx, 0);
    let full = thumb_alpha(cx);
    assert!(full > 0.);
    frame(cx, 500);
    let old = handle.0.borrow().base_handle.offset();
    cx.simulate_event(maui::ScrollEvent {
        position: point(px(100.), px(100.)),
        delta: maui::ScrollDelta::Pixels(point(px(0.), px(-75.))),
        ..Default::default()
    });
    frame(cx, 0);
    assert_ne!(handle.0.borrow().base_handle.offset(), old);
    // No forced redraws. Only show frames that the scrollbar itself requested.
    for ms in [200, 550, 150] {
        cx.executor().advance_clock(Duration::from_millis(ms));
        cx.run_until_parked();
        cx.update(|w, cx| w.simulate_next_frame(cx));
        cx.run_until_parked();
        let alpha = thumb_alpha(cx);
        match ms {
            200 => assert_eq!(alpha, full),
            550 => assert!(alpha > 0. && alpha < full, "{alpha}"),
            _ => assert_eq!(alpha, 0.),
        }
    }
}

#[maui::test]
fn dropdown_exit_is_visible_but_immediately_releases_input(cx: &mut TestAppContext) {
    struct Choice(u32);
    impl Render for Choice {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .w(px(260.))
                .child(DropdownMenu::new(
                    "fruit",
                    "Fruit",
                    ["Apple", "Pear"],
                    None,
                    |_, _, _| panic!("closed option was pressed"),
                ))
                .child(
                    div()
                        .id("beneath")
                        .w_full()
                        .h(px(180.))
                        .on_click(cx.listener(|s, _, _, _| s.0 += 1)),
                )
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Choice(0));
    cx.simulate_resize(size(px(320.), px(400.)));
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab down");
    frame(cx, 0);
    frame(cx, 600);
    let (x, y) = position(cx, "Apple").expect("dropdown should be open");
    let panel = |cx: &mut VisualTestContext| {
        cx.update(|w, _| {
            w.painted_quads()
                .into_iter()
                .filter(|q| q.bounds.size.height.0 / w.scale_factor() > 80.)
                .filter_map(|q| q.background.as_solid())
                .map(|c| c.a)
                .fold(0., f32::max)
        })
    };
    let full = panel(cx);
    assert!(full > 0.);
    cx.simulate_keystrokes("escape");
    frame(cx, 0);
    assert!(position(cx, "Apple").is_none());
    frame(cx, 55);
    let fading = panel(cx);
    assert!(fading > 0. && fading < full, "{fading} / {full}");
    cx.simulate_click(point(px(x + 24.), px(y + 12.)), Modifiers::none());
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(view.read(cx).0, 1));
    frame(cx, 600);
    assert_eq!(panel(cx), 0.);
}

#[maui::test]
fn reordered_rows_follow_drag_then_settle_after_cancel_commit_or_key(cx: &mut TestAppContext) {
    struct Tasks(Vec<&'static str>);
    impl Render for Tasks {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let tasks = self.0.clone();
            let change = cx.processor(|s, (from, to), _, cx| {
                let name = s.0.remove(from);
                s.0.insert(to, name);
                cx.notify()
            });
            div()
                .w(px(280.))
                .h(px(200.))
                .child(ReorderableListView::new(
                    "tasks",
                    tasks.len(),
                    50.,
                    move |i, _, _| {
                        div()
                            .id("task")
                            .role(maui::Role::Button)
                            .aria_label(tasks[i])
                            .size_full()
                            .child(tasks[i])
                    },
                    move |i, j, w, cx| change((i, j), w, cx),
                ))
        }
    }
    let (view, cx) = cx.add_window_view(|_, _| Tasks(vec!["A", "B", "C", "D"]));
    cx.simulate_accessibility_activation();
    let y = |cx: &mut VisualTestContext, name: &str| position(cx, name).unwrap().1;
    let touch = |cx: &mut VisualTestContext, phase, y| {
        cx.simulate_event(maui::TouchEvent {
            id: maui::TouchId(1),
            phase,
            position: point(px(250.), px(y)),
            ..Default::default()
        });
        frame(cx, 0);
    };
    use maui::TouchPhase::{Cancelled, Ended, Moved, Started};
    let top = y(cx, "A");
    for end in [Cancelled, Ended] {
        touch(cx, Started, 20.);
        touch(cx, Moved, 110.);
        assert_eq!(y(cx, "A"), top + 90.);
        frame(cx, 60);
        assert!(y(cx, "B") > top && y(cx, "B") < top + 50.);
        touch(cx, end, 110.);
        assert_eq!(y(cx, "A"), top + 90.);
        frame(cx, 900);
        if end == Cancelled {
            assert_eq!(y(cx, "A"), top);
        }
    }
    cx.update(|_, cx| assert_eq!(view.read(cx).0, ["B", "C", "A", "D"]));
    assert_eq!(y(cx, "A"), top + 100.);
    cx.simulate_keystrokes("tab down");
    frame(cx, 0);
    cx.update(|_, cx| assert_eq!(view.read(cx).0, ["C", "B", "A", "D"]));
    frame(cx, 60);
    assert!(y(cx, "B") > top && y(cx, "B") < top + 50.);
    frame(cx, 900);
    assert_eq!(y(cx, "B"), top + 50.);
}

#[maui::test]
fn collapsing_title_tracks_the_scroll_without_jumping_between_rows(cx: &mut TestAppContext) {
    struct Header(maui::ScrollHandle);
    impl Render for Header {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            AppBar::new("header", "Inbox")
                .size(AppBarSize::Large)
                .leading(div().w(px(60.)).h(px(48.)))
                .child(div().w(px(36.)).h(px(48.)))
                .track(&self.0)
        }
    }
    let handle = maui::ScrollHandle::new();
    let (_, cx) = cx.add_window_view(|_, _| Header(handle.clone()));
    cx.simulate_resize(size(px(390.), px(500.)));
    cx.simulate_accessibility_activation();
    let (left, bottom) = position(cx, "Inbox").unwrap();
    assert_eq!(left, 16.);
    let mut previous = (left, bottom);
    for offset in 1..=56 {
        handle.set_offset(point(px(0.), px(-(offset as f32))));
        let current = position(cx, "Inbox").unwrap();
        assert!(
            (current.0 - previous.0).abs() <= 6. && (current.1 - previous.1).abs() <= 2.,
            "jump at {offset} from {previous:?} to {current:?}"
        );
        previous = current;
    }
    assert_eq!(previous.0, 84.);
    assert!(bottom - previous.1 > 40.);
}

#[maui::test]
fn vetoed_sheet_drag_springs_back_and_can_be_dismissed_later(cx: &mut TestAppContext) {
    use std::{cell::Cell, rc::Rc};
    let (_, cx) = cx.add_window_view(|_, _| Screen);
    cx.simulate_resize(size(px(400.), px(800.)));
    cx.simulate_accessibility_activation();
    let requests = Rc::new(Cell::new(0));
    let count = requests.clone();
    cx.update(|w, cx| {
        BottomSheet::show(w, cx, move |reply: ui::Response<()>, _, _| {
            let count = count.clone();
            reply.on_dismiss_request(move || {
                count.set(count.get() + 1);
                count.get() > 1
            });
            BottomSheet::new("guarded", "Actions", move |w, _| {
                reply.dismiss(w);
            })
            .detents([0.4, 0.8])
            .dismiss_outside(false)
            .child(Button::new("item", "Item").on_click(|_, _, _| {}))
        })
        .detach()
    });
    frame(cx, 0);
    frame(cx, 1000);
    let home = sheet_y(cx);
    cx.simulate_click(point(px(100.), px(80.)), Modifiers::none());
    frame(cx, 16);
    assert_eq!(requests.get(), 0);
    let at = |y| point(px(200.), px(y));
    cx.simulate_mouse_down(at(500.), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_move(at(710.), MouseButton::Left, Modifiers::none());
    cx.simulate_mouse_up(at(710.), MouseButton::Left, Modifiers::none());
    frame(cx, 0);
    assert_eq!(requests.get(), 1);
    let released = sheet_y(cx);
    assert!(released > home + 150.);
    frame(cx, 80);
    let settling = sheet_y(cx);
    assert!(home < settling && settling < released);
    frame(cx, 1000);
    assert_eq!(sheet_y(cx), home);
    cx.simulate_keystrokes("escape");
    frame(cx, 0);
    frame(cx, 1000);
    assert_eq!(requests.get(), 2);
    assert!(position(cx, "Actions").is_none());
}
