use material_ui::*;
use maui::{
    App, Context, Entity, TestAppContext, TouchPhase, VisualTestContext, Window,
    accesskit::{Action, NodeId},
    div, point,
    prelude::*,
    px,
};

fn node(cx: &mut VisualTestContext, label: &str) -> NodeId {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .map(|n| n.0)
            .unwrap_or_else(|| panic!("missing node {label}"))
    })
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

struct Signup {
    form: Entity<FormState>,
}
impl Render for Signup {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(360.))
            .child(Form::new("signup", &self.form).submit_button("Join"))
    }
}
#[maui::test]
fn validation_focus_accessibility_and_reset(cx: &mut TestAppContext) {
    let count = std::rc::Rc::new(std::cell::Cell::new(0));
    let record = count.clone();
    let (root, cx) = cx.add_window_view(move |_, cx| Signup {
        form: cx.new(|_| {
            FormState::new([
                FormField::new("name", "Name")
                    .validate(|s, _| s.is_empty().then(|| "Required".into())),
                FormField::new("confirm", "Repeat")
                    .validate(|s, all| (s != all["name"]).then(|| "Does not match".into())),
            ])
            .on_submit(move |_, _, _| record.set(record.get() + 1))
        }),
    });
    cx.simulate_accessibility_activation();
    let form = cx.update(|_, cx| root.read(cx).form.clone());
    let join = node(cx, "Join");
    cx.simulate_accessibility_action(join, Action::Click, None);
    cx.run_until_parked();
    let name = node(cx, "Name");
    cx.update(|w, cx| {
        assert_eq!(form.read(cx).error("name"), Some("Required"));
        let tree = w.last_a11y_tree_update().unwrap();
        assert_eq!(tree.focus, name);
        let n = &tree.nodes.iter().find(|p| p.0 == name).unwrap().1;
        assert!(n.invalid().is_some());
        assert_eq!(n.description(), Some("Required"));
    });
    cx.simulate_keystrokes("a tab b");
    cx.update(|w, cx| assert!(!FormState::submit(&form, w, cx)));
    cx.update(|_, cx| assert_eq!(form.read(cx).error("confirm"), Some("Does not match")));
    cx.simulate_keystrokes("backspace a enter");
    cx.run_until_parked();
    assert_eq!(count.get(), 1);
    cx.update(|_, cx| {
        assert!(form.read(cx).is_dirty());
        form.update(cx, |s, cx| s.reset(cx));
        assert!(!form.read(cx).is_dirty());
        assert_eq!(form.read(cx).error("name"), None);
    });
    let id = node(cx, "Name");
    cx.update(|w, _| {
        let tree = w.last_a11y_tree_update().unwrap();
        let n = &tree.nodes.iter().find(|p| p.0 == id).unwrap().1;
        assert!(n.invalid().is_none() && n.description().is_none());
    });
}
#[maui::test]
fn pending_submission_blocks_duplicates_and_reset_discards_it(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, cx| Signup {
        form: cx.new(|_| {
            FormState::new([FormField::new("a", "A")]).on_submit_async(|_| std::future::pending())
        }),
    });
    cx.update(|w, cx| {
        let form = root.read(cx).form.clone();
        assert!(FormState::submit(&form, w, cx));
        assert!(!FormState::submit(&form, w, cx));
        form.update(cx, |s, cx| s.reset(cx));
        assert!(!form.read(cx).is_submitting());
    });
}

struct Feed {
    scroll: maui::ScrollHandle,
    refreshes: usize,
    busy: bool,
}
impl Render for Feed {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.)).h(px(240.)).child(
            PullToRefresh::new("pull", &self.scroll, self.busy, {
                let update = cx.processor(|s, (), _, cx| {
                    s.busy = true;
                    s.refreshes += 1;
                    cx.notify()
                });
                move |w, cx| update((), w, cx)
            })
            .child(
                ScrollView::new("feed")
                    .track(&self.scroll)
                    .child(div().h(px(800.)).flex_none()),
            ),
        )
    }
}
#[maui::test]
fn refresh_only_after_release_at_top_and_no_repeat(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Feed {
        scroll: maui::ScrollHandle::new(),
        refreshes: 0,
        busy: false,
    });
    cx.run_until_parked();
    let pull = |cx: &mut VisualTestContext, dy: f32, end| {
        touch(cx, TouchPhase::Started, 100., 100.);
        touch(cx, TouchPhase::Moved, 100., 100. + dy);
        // Stop the finger before lifting so the next gesture starts from rest.
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(160));
        touch(cx, end, 100., 100. + dy);
    };
    pull(cx, 95., TouchPhase::Cancelled);
    pull(cx, 32., TouchPhase::Ended);
    pull(cx, -70., TouchPhase::Ended);
    cx.update(|_, cx| assert!(root.read(cx).scroll.offset().y < px(0.)));
    pull(cx, 100., TouchPhase::Ended);
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).refreshes, 0);
        root.read(cx).scroll.set_offset(point(px(0.), px(0.)));
    });
    pull(cx, 90., TouchPhase::Ended);
    pull(cx, 90., TouchPhase::Ended);
    cx.update(|_, cx| assert_eq!(root.read(cx).refreshes, 1));
}

#[derive(Default)]
struct Slides(usize);
impl Render for Slides {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div().w(px(320.)).h(px(180.)).child(Carousel::new(
            "slides",
            "Slides",
            100_000,
            self.0,
            |i, _, _| format!("Slide {i}"),
            cx.processor(|s, i, _, cx| {
                s.0 = i;
                cx.notify()
            }),
        ))
    }
}
#[maui::test]
fn carousel_accepts_swipe_keyboard_and_screen_reader_actions(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Slides::default());
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab right");
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 1));
    touch(cx, TouchPhase::Started, 200., 60.);
    touch(cx, TouchPhase::Moved, 84., 60.);
    touch(cx, TouchPhase::Ended, 70., 60.);
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 2));
    let target = node(cx, "Slides");
    cx.simulate_accessibility_action(target, Action::Decrement, None);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, 1));
}
#[maui::test]
fn adjacent_carousels_track_separate_drags(cx: &mut TestAppContext) {
    #[derive(Default)]
    struct Pair([usize; 2]);
    impl Render for Pair {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            div()
                .flex()
                .flex_col()
                .children(["first", "second"].into_iter().enumerate().map(|(at, id)| {
                    div().w(px(320.)).h(px(180.)).child(Carousel::new(
                        id,
                        id,
                        5,
                        self.0[at],
                        |i, _, _| format!("Slide {i}"),
                        cx.processor(move |s, i, _, cx| {
                            s.0[at] = i;
                            cx.notify()
                        }),
                    ))
                }))
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Pair::default());
    touch(cx, TouchPhase::Started, 100., 235.);
    touch(cx, TouchPhase::Moved, 100., 160.);
    touch(cx, TouchPhase::Ended, 100., 160.);
    touch(cx, TouchPhase::Started, 200., 55.);
    touch(cx, TouchPhase::Moved, 100., 55.);
    touch(cx, TouchPhase::Ended, 80., 55.);
    cx.update(|_, cx| assert_eq!(root.read(cx).0, [1, 0]));
}
#[maui::test]
fn range_uses_explicit_activation_across_months(cx: &mut TestAppContext) {
    struct Calendar(DateRange);
    impl Render for Calendar {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let min = Date::new(2028, 2, 28).unwrap();
            let max = Date::new(2028, 3, 1).unwrap();
            DateRangePicker::new(
                "range",
                self.0,
                cx.processor(|s, r, _, cx| {
                    s.0 = r;
                    cx.notify()
                }),
            )
            .bounds(min..=max)
        }
    }
    let start = Date::new(2028, 2, 28).unwrap();
    let end = Date::new(2028, 3, 1).unwrap();
    let (root, cx) = cx.add_window_view(|_, _| Calendar(DateRange::starting(start)));
    cx.simulate_accessibility_activation();
    let initial = node(cx, "2028-02-28");
    cx.simulate_accessibility_action(initial, Action::Focus, None);
    cx.run_until_parked();
    cx.simulate_keystrokes("right right right");
    cx.update(|_, cx| assert!(root.read(cx).0.end().is_none()));
    let id = node(cx, "2028-03-01");
    cx.update(|w, _| assert_eq!(w.last_a11y_tree_update().unwrap().focus, id));
    cx.simulate_accessibility_action(id, Action::Click, None);
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).0, DateRange::new(end, start)));
}

#[test]
fn locale_fallback_is_specific_and_case_insensitive() {
    let mut fr = MaterialStrings::ENGLISH;
    fr.hour = "Heure";
    let locales = Localizations::default().with("fr", fr);
    assert_eq!(locales.resolve("FR_ca").hour, "Heure");
    assert_eq!(locales.resolve("zh-Hant-HK").hour, "小时");
    assert_eq!(locales.resolve("other").hour, "Hour");
}
#[maui::test]
fn scoped_themes_are_isolated_in_siblings_and_popup_content(cx: &mut TestAppContext) {
    #[derive(maui::IntoElement)]
    struct Probe(bool);
    impl RenderOnce for Probe {
        fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
            assert_eq!(
                Theme::current(w, cx).colors,
                if self.0 {
                    ColorScheme::dark()
                } else {
                    ColorScheme::light()
                }
            );
            div().child("Test")
        }
    }
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
                .child(
                    Theme::dark()
                        .scope(div().child(Probe(true)).child(maui::deferred(Probe(true)))),
                )
                .child(Probe(false))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Page);
    cx.run_until_parked();
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        assert!(w.inherited::<Themes>().is_none());
    });
}
#[cfg(debug_assertions)]
#[maui::test]
fn adaptive_navigation_reflows_on_window_resize(cx: &mut TestAppContext) {
    struct Page;
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            Scaffold::new()
                .adaptive_navigation(NavigationBar::new(
                    "nav",
                    ["Home", "Tasks"],
                    1,
                    |_, _, _| {},
                ))
                .child(div().size_full().debug_selector(|| "body".into()))
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Page);
    let platform = cx.platform_window();
    for width in [390., 740., 1040., 390.] {
        platform.simulate_resize(maui::size(px(width), px(640.)));
        cx.run_until_parked();
        let body = cx.debug_bounds("body").unwrap();
        if width < 600. {
            assert_eq!(body.left(), px(0.));
            assert!(body.bottom() < px(640.))
        } else if width < 840. {
            assert!(body.left() >= px(84.) && body.left() < px(300.));
        } else {
            assert_eq!(body.left(), px(300.))
        }
    }
}

#[maui::test]
fn async_submit_reports_failure_and_allows_retry(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, cx| Signup {
        form: cx.new(|_| {
            FormState::new([FormField::new("name", "Name")]).on_submit_async(|v| async move {
                if v["name"].is_empty() {
                    Err("Enter a name".into())
                } else {
                    Ok(())
                }
            })
        }),
    });
    let form = cx.update(|_, cx| root.read(cx).form.clone());
    cx.update(|w, cx| assert!(FormState::submit(&form, w, cx)));
    cx.run_until_parked();
    cx.update(|w, cx| {
        assert_eq!(form.read(cx).submission_error(), Some("Enter a name"));
        assert!(!form.read(cx).is_submitting());
        form.update(cx, |s, cx| s.set("name", "Alex".into(), cx));
        assert!(FormState::submit(&form, w, cx));
    });
    cx.run_until_parked();
    cx.update(|_, cx| assert!(form.read(cx).submission_error().is_none()));
}

#[maui::test]
fn inherited_typography_scales_once_in_nested_scopes(cx: &mut TestAppContext) {
    #[derive(maui::IntoElement)]
    struct Probe;
    impl RenderOnce for Probe {
        fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
            let t = Theme::current(w, cx);
            let scale = w.system_preferences().text_scale;
            assert_eq!(t.typography.headline_large.size, 32. * scale);
            assert_eq!(t.typography.label_small.line_height, 16. * scale);
            div()
                .type_style(t.typography.headline_large)
                .child("Heading")
        }
    }
    struct Page;
    impl Render for Page {
        fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            Theme::current(w, cx).scope(Probe)
        }
    }
    let (_, cx) = cx.add_window_view(|_, _| Page);
    let prefs = maui::SystemPreferences {
        text_scale: 1.5,
        ..Default::default()
    };
    cx.platform_window().simulate_preferences_change(prefs);
    cx.run_until_parked();
    cx.update(|w, cx| {
        assert_eq!(w.system_preferences().text_scale, 1.5);
        w.draw(cx).clear(cx);
    });
}

#[maui::test]
fn large_autocomplete_commits_only_the_latest_result(cx: &mut TestAppContext) {
    struct Search {
        labels: Suggestions,
        value: String,
    }
    impl Render for Search {
        fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
            let weak = cx.weak_entity();
            div().w(px(320.)).child(
                Autocomplete::new(
                    "cities",
                    self.value.clone(),
                    self.labels.clone(),
                    move |value, cx| {
                        let _ = weak.update(cx, |s, cx| {
                            s.value = value;
                            cx.notify()
                        });
                    },
                )
                .label("City")
                .limit(10),
            )
        }
    }
    let (root, cx) = cx.add_window_view(|_, _| Search {
        labels: Suggestions::new((0..100_000).map(|i| format!("City {i}"))),
        value: String::new(),
    });
    cx.simulate_accessibility_activation();
    cx.simulate_keystrokes("tab");
    cx.simulate_input("9999");
    cx.simulate_input("9");
    cx.run_until_parked();
    node(cx, "City 99999");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    cx.update(|_, cx| assert_eq!(root.read(cx).value, "City 99999"));
}

#[maui::test]
fn changing_a_scope_invalidates_a_cached_view(cx: &mut TestAppContext) {
    struct Child(std::rc::Rc<std::cell::Cell<u32>>);
    impl Render for Child {
        fn render(&mut self, w: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            self.0.set(*w.inherited::<u32>().unwrap());
            div().size_full()
        }
    }
    struct Page {
        token: u32,
        child: Entity<Child>,
    }
    impl Render for Page {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let view = self
                .child
                .clone()
                .cached(maui::StyleRefinement::default().size(px(50.)));
            maui::ui::scope(self.token, maui::deferred(view))
        }
    }
    let seen = std::rc::Rc::new(std::cell::Cell::new(0));
    let observer = seen.clone();
    let (root, cx) = cx.add_window_view(|_, cx| Page {
        token: 7,
        child: cx.new(|_| Child(observer)),
    });
    cx.run_until_parked();
    assert_eq!(seen.get(), 7);
    cx.update(|_, cx| {
        root.update(cx, |s, cx| {
            s.token = 8;
            cx.notify()
        })
    });
    cx.run_until_parked();
    assert_eq!(seen.get(), 8);
}
