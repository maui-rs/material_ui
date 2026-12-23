use super::*;
use maui::{
    AccessibleAction, Axis, DragDirection, HitboxBehavior, ScrollHandle, TouchDragEvent,
    TouchPhase, canvas,
};
use std::cell::Cell;

type Item = Box<dyn FnMut(usize, &mut Window, &mut App) -> AnyElement>;

/// Determines which items share the visible area.
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum CarouselLayout {
    #[default]
    FullScreen,
    Hero,
    MultiBrowse,
    Uncontained,
}

/// A controlled carousel. The item builder only runs for visible slots.
#[derive(maui::IntoElement)]
pub struct Carousel {
    id: ElementId,
    label: SharedString,
    count: usize,
    index: usize,
    item: Item,
    layout: CarouselLayout,
    change: Change<usize>,
}
impl Carousel {
    pub fn layout(mut self, layout: CarouselLayout) -> Self {
        self.layout = layout;
        self
    }
    pub fn new<R: IntoElement>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        count: usize,
        current: usize,
        mut item: impl FnMut(usize, &mut Window, &mut App) -> R + 'static,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            count,
            index: current.min(count.saturating_sub(1)),
            item: Box::new(move |i, w, cx| item(i, w, cx).into_any_element()),
            change: Rc::new(change),
            layout: CarouselLayout::default(),
        }
    }
}
impl RenderOnce for Carousel {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = *MaterialStrings::current(w, cx);
        let (i, count) = (self.index, self.count);
        let rtl = w.system_preferences().right_to_left;
        let root = column()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label)
            .size_full();
        if count == 0 {
            return root;
        }
        let step = Rc::new(move |next: bool, w: &mut Window, cx: &mut App| {
            if next && i + 1 < count {
                (self.change)(i + 1, w, cx)
            } else if !next && i > 0 {
                (self.change)(i - 1, w, cx)
            }
        });
        let mut root = root
            .aria_value(format!("{} / {}", i + 1, count))
            .focusable()
            .tab_stop(true);
        for (action, next) in [
            (AccessibleAction::Increment, true),
            (AccessibleAction::Decrement, false),
        ] {
            if (next && i + 1 < count) || (!next && i > 0) {
                let step = step.clone();
                root = root.on_a11y_action(action, move |_, w, cx| step(next, w, cx));
            }
        }
        let buttons = [false, true].map(|next| {
            let label = if next {
                strings.next_item
            } else {
                strings.previous_item
            };
            let icon = if next != rtl { Icon::Next } else { Icon::Back };
            let step = step.clone();
            IconButton::new(if next { "next" } else { "previous" }, label, icon)
                .disabled(if next { i + 1 >= count } else { i == 0 })
                .on_click(move |_, w, cx| step(next, w, cx))
        });
        let [prev, next] = buttons;
        let keys = step.clone();
        let offset = w.use_keyed_state((self.id.clone(), "swipe"), cx, |_, _| 0f32);
        let x = *offset.read(cx);
        let t = Theme::current(w, cx);
        let widths: &[f32] = match self.layout {
            CarouselLayout::FullScreen => &[1.],
            CarouselLayout::Hero => &[0.8, 0.2],
            CarouselLayout::MultiBrowse => &[0.55, 0.30, 0.15],
            CarouselLayout::Uncontained => &[0.45, 0.45, 0.45],
        };
        let len = widths.len().min(count);
        let first = i.min(count - len);
        let trailing = self.layout == CarouselLayout::Uncontained && len == 3 && i == count - 1;
        let mut pages = row()
            .size_full()
            .relative()
            .left(px(x))
            .when(trailing, |el| el.ml(relative(-0.35)));
        for slot in 0..len {
            let j = first + slot;
            let order = if j >= i { j - i } else { len - (i - j) };
            let ratio = if len == 1 {
                1.
            } else if len < widths.len() {
                widths[order] / widths[..len].iter().sum::<f32>()
            } else {
                widths[order]
            };
            let ratio = t
                .motion
                .sample(
                    (self.id.clone(), ["first", "second", "third"][slot]),
                    ratio,
                    t.motion.spatial,
                    w,
                    cx,
                )
                .clamp(0., 1.);
            let page = div()
                .h_full()
                .w(relative(ratio))
                .flex_none()
                .when(len > 1, |el| el.px(px(4.)))
                .child(
                    div()
                        .size_full()
                        .overflow_hidden()
                        .when(len > 1, |el| el.rounded(px(t.corners.extra_large)))
                        .child(PageTransition::new(
                            ("page", slot),
                            j,
                            (self.item)(j, w, cx),
                        )),
                );
            pages = pages.child(page);
        }
        let swipe = drag_listener(
            self.id,
            w,
            cx,
            move |w| {
                w.claim_touch_drag_on_axis(Axis::Horizontal);
                true
            },
            move |e, w, cx| {
                let dx = f32::from(e.position.x - e.start_position.x);
                offset.update(cx, |x, cx| {
                    *x = if e.phase == TouchPhase::Moved {
                        dx.clamp(-80., 80.) * 0.45
                    } else {
                        0.
                    };
                    cx.notify();
                });
                if e.phase == TouchPhase::Ended && dx.abs() >= 40. {
                    step((dx < 0.) != rtl, w, cx)
                }
            },
        );
        root.on_key_down(move |e, w, cx| {
            if !e.keystroke.modifiers.modified()
                && !w.default_prevented()
                && matches!(e.keystroke.key.as_str(), "left" | "right")
            {
                w.prevent_default();
                cx.stop_propagation();
                keys((e.keystroke.key == "right") != rtl, w, cx);
            }
        })
        .child(
            div()
                .w_full()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .child(swipe)
                .child(pages),
        )
        .child(
            center()
                .w_full()
                .gap(px(12.))
                .child(prev)
                .child(format!("{} / {}", i + 1, count))
                .child(next),
        )
    }
}

// Only start from the hit-tested region. A child slider or a nested scroll
// control gets first refusal. After capture, continue outside the original bounds.
fn drag_listener(
    id: impl Into<ElementId>,
    w: &mut Window,
    cx: &mut App,
    start: impl Fn(&mut Window) -> bool + 'static,
    drag: impl Fn(&TouchDragEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let armed = w
        .use_keyed_state((id.into(), "drag"), cx, |_, _| Rc::new(Cell::new(false)))
        .read(cx)
        .clone();
    canvas(
        |bounds, w, _| w.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds, hit, w, _| {
            w.on_mouse_event(move |e: &TouchDragEvent, phase, w, cx| {
                if !phase.bubble() {
                    // A drag offered on the previous touch can become a scroll.
                    // Reset even if another control consumes the new start.
                    if e.phase == TouchPhase::Started {
                        armed.set(false);
                    }
                    return;
                }
                if e.phase == TouchPhase::Started {
                    armed.set(bounds.contains(&e.start_position) && hit.is_hovered(w) && start(w));
                    if armed.get() {
                        cx.stop_propagation()
                    }
                } else if armed.get() {
                    if e.phase != TouchPhase::Moved {
                        armed.set(false)
                    }
                    drag(e, w, cx);
                    cx.stop_propagation()
                }
            })
        },
    )
    .absolute()
    .size_full()
}

/// Wrap a vertical viewport and pass the same scroll handle to both. A normal
/// upward scroll remains a scroll even if it starts at the top of the list.
#[derive(maui::IntoElement)]
pub struct PullToRefresh {
    id: ElementId,
    handle: ScrollHandle,
    refreshing: bool,
    refresh: WindowCallback,
    children: Vec<AnyElement>,
    threshold: f32,
}
parent!(PullToRefresh);
impl PullToRefresh {
    pub fn new(
        id: impl Into<ElementId>,
        handle: &ScrollHandle,
        refreshing: bool,
        refresh: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            handle: handle.clone(),
            refreshing,
            refresh: Rc::new(refresh),
            children: Vec::new(),
            threshold: 72.,
        }
    }
    pub fn threshold(mut self, distance: maui::Pixels) -> Self {
        self.threshold = f32::from(distance).max(16.);
        self
    }
}
impl RenderOnce for PullToRefresh {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = *MaterialStrings::current(w, cx);
        let state = w.use_keyed_state((self.id.clone(), "pull"), cx, |_, _| 0f32);
        let p = *state.read(cx);
        let busy = self.refreshing;
        let mut root = div()
            .id(self.id.clone())
            .size_full()
            .relative()
            .role(Role::Group)
            .aria_label(if busy {
                strings.refreshing
            } else if p >= 1. {
                strings.release_to_refresh
            } else {
                strings.refresh
            });
        if !busy {
            let refresh = self.refresh.clone();
            let keyboard = self.refresh.clone();
            let threshold = self.threshold;
            root = root
                .focusable()
                .tab_stop(true)
                .on_a11y_action(AccessibleAction::Click, move |_, w, cx| refresh(w, cx))
                .on_key_down(move |event, w, cx| {
                    if !w.default_prevented()
                        && !event.keystroke.modifiers.modified()
                        && event.keystroke.key == "f5"
                    {
                        w.prevent_default();
                        cx.stop_propagation();
                        keyboard(w, cx)
                    }
                })
                .child(drag_listener(
                    self.id,
                    w,
                    cx,
                    move |w| {
                        if self.handle.offset().y < px(0.) {
                            return false;
                        }
                        w.claim_touch_drag_in_direction(DragDirection::Down);
                        true
                    },
                    move |e, w, cx| {
                        let ratio = (f32::from(e.position.y - e.start_position.y) / threshold)
                            .clamp(0., 1.);
                        state.update(cx, |s, cx| {
                            *s = if e.phase == TouchPhase::Moved {
                                ratio
                            } else {
                                0.
                            };
                            cx.notify()
                        });
                        if e.phase == TouchPhase::Ended && ratio >= 1. {
                            (self.refresh)(w, cx)
                        }
                    },
                ));
        }
        root.children(self.children).when(p > 0. || busy, |root| {
            root.child(
                center()
                    .absolute()
                    .w_full()
                    .top(px(if busy { 12. } else { p * 52. - 40. }))
                    .child(if busy {
                        LoadingIndicator::new("refresh", strings.refreshing).contained()
                    } else {
                        LoadingIndicator::new("refresh", strings.refresh)
                            .contained()
                            .progress(p)
                    }),
            )
        })
    }
}
