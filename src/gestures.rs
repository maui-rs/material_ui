use super::*;
type RefreshObserver = Rc<dyn Fn(RefreshStatus, &mut App)>;
use maui::{AccessibleAction, DragDirection, ScrollHandle, TouchPhase};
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
    vertical: bool,
    reverse: bool,
    threshold: Option<f32>,
    progress: Option<ui::PageProgress>,
    layout: CarouselLayout,
    weights: Option<Vec<u32>>,
    change: Change<usize>,
}
impl Carousel {
    pub fn vertical(mut self, value: bool) -> Self {
        self.vertical = value;
        self
    }
    pub fn reverse(mut self, value: bool) -> Self {
        self.reverse = value;
        self
    }
    pub fn snap_threshold(mut self, threshold: f32) -> Self {
        self.threshold = Some(threshold);
        self
    }
    pub fn progress(mut self, progress: &ui::PageProgress) -> Self {
        self.progress = Some(progress.clone());
        self
    }
    pub fn layout(mut self, layout: CarouselLayout) -> Self {
        self.layout = layout;
        self.weights = None;
        self
    }
    /// Set proportional item widths, e.g. `[6, 3, 1]`. The active item
    /// uses the first weight. Calling `layout` restores a preset.
    pub fn weights(mut self, weights: impl AsRef<[u32]>) -> Self {
        let weights = weights.as_ref();
        assert!(
            !weights.is_empty() && !weights.contains(&0),
            "expected positive carousel weights"
        );
        self.weights = Some(weights.to_vec());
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
            vertical: false,
            reverse: false,
            threshold: None,
            progress: None,
            layout: CarouselLayout::default(),
            weights: None,
        }
    }
}
impl RenderOnce for Carousel {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = *MaterialStrings::current(w, cx);
        let (i, count) = (self.index, self.count);
        let vertical = self.vertical;
        let rtl = (!vertical && w.system_preferences().right_to_left) ^ self.reverse;
        let root = column()
            .id(self.id.clone())
            .role(Role::Group)
            .aria_label(self.label)
            .size_full();
        if count == 0 {
            return root;
        }
        let change = self.change.clone();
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
            let icon = match (vertical, next != rtl) {
                (true, true) => Icon::Down,
                (true, false) => Icon::Up,
                (false, true) => Icon::Next,
                (false, false) => Icon::Back,
            };
            let step = step.clone();
            IconButton::new(if next { "next" } else { "previous" }, label, icon)
                .disabled(if next { i + 1 >= count } else { i == 0 })
                .on_click(move |_, w, cx| step(next, w, cx))
        });
        let [prev, next] = buttons;
        let keys = step.clone();
        let t = Theme::current(w, cx);
        let widths: &[f32] = match self.layout {
            CarouselLayout::FullScreen => &[1.],
            CarouselLayout::Hero => &[0.8, 0.2],
            CarouselLayout::MultiBrowse => &[0.55, 0.30, 0.15],
            CarouselLayout::Uncontained => &[0.45, 0.45, 0.45],
        };
        let multi = self
            .weights
            .as_ref()
            .map_or(widths.len(), Vec::len)
            .min(count)
            > 1;
        let pages = ui::PageView::new(
            self.id,
            count,
            i,
            move |j, w, cx| {
                div().size_full().when(multi, |el| el.px(px(4.))).child(
                    div()
                        .size_full()
                        .overflow_hidden()
                        .when(multi, |el| el.rounded(px(t.corners.extra_large)))
                        .child((self.item)(j, w, cx)),
                )
            },
            move |i, w, cx| change(i, w, cx),
        );
        let mut pages = pages
            .axis(if vertical {
                maui::Axis::Vertical
            } else {
                maui::Axis::Horizontal
            })
            .reverse(self.reverse);
        if let Some(threshold) = self.threshold {
            pages = pages.snap_threshold(threshold);
        }
        if let Some(progress) = self.progress {
            pages = pages.progress(&progress);
        }
        let pages = match self.weights {
            Some(weights) => pages.weights(weights),
            None => pages.widths(widths),
        }
        .motion((!t.motion.is_disabled()).then_some(t.motion.spatial));
        root.on_key_down(move |e, w, cx| {
            if !e.keystroke.modifiers.modified()
                && !w.default_prevented()
                && matches!(
                    (vertical, e.keystroke.key.as_str()),
                    (false, "left" | "right") | (true, "up" | "down")
                )
            {
                w.prevent_default();
                cx.stop_propagation();
                keys(
                    matches!(e.keystroke.key.as_str(), "right" | "down") != rtl,
                    w,
                    cx,
                );
            }
        })
        .child(
            div()
                .w_full()
                .relative()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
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

/// Wrap a vertical viewport and pass the same scroll handle to both. A normal
/// upward scroll remains a scroll even if it starts at the top of the list.
#[derive(maui::IntoElement)]
pub struct PullToRefresh {
    on_status: Option<RefreshObserver>,
    indicator: Option<Box<dyn FnOnce(RefreshStatus, f32) -> AnyElement>>,
    trigger: RefreshTrigger,
    id: ElementId,
    handle: ScrollHandle,
    refreshing: bool,
    refresh: WindowCallback,
    children: Vec<AnyElement>,
    threshold: f32,
}
parent!(PullToRefresh);
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshStatus {
    Idle,
    Dragging,
    Armed,
    Refreshing,
    Settling,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RefreshTrigger {
    AtEdge,
    Anywhere,
}
impl PullToRefresh {
    pub fn trigger(mut self, trigger: RefreshTrigger) -> Self {
        self.trigger = trigger;
        self
    }
    pub fn on_status(mut self, f: impl Fn(RefreshStatus, &mut App) + 'static) -> Self {
        self.on_status = Some(Rc::new(f));
        self
    }
    pub fn indicator<E: IntoElement>(
        mut self,
        f: impl FnOnce(RefreshStatus, f32) -> E + 'static,
    ) -> Self {
        self.indicator = Some(Box::new(move |s, p| f(s, p).into_any_element()));
        self
    }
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
            trigger: RefreshTrigger::AtEdge,
            indicator: None,
            on_status: None,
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
        let drag = *state.read(cx);
        let busy = self.refreshing;
        let motion = Theme::current(w, cx).motion;
        let p = ui::spring_value(
            (self.id.clone(), "refresh-offset"),
            if busy { 1. } else { drag },
            motion.spring(motion.spatial).filter(|_| drag == 0.),
            w,
            cx,
        )
        .clamp(0., 1.);
        let status = if busy {
            RefreshStatus::Refreshing
        } else if drag >= 1. {
            RefreshStatus::Armed
        } else if drag > 0. {
            RefreshStatus::Dragging
        } else if p > 0. {
            RefreshStatus::Settling
        } else {
            RefreshStatus::Idle
        };
        if let Some(on_status) = self.on_status {
            let last =
                w.use_keyed_state(
                    (self.id.clone(), "status"),
                    cx,
                    |_, _| None::<RefreshStatus>,
                );
            if *last.read(cx) != Some(status) {
                last.update(cx, |s, _| *s = Some(status));
                cx.defer(move |cx| on_status(status, cx))
            }
        }
        let mut root = div()
            .id(self.id.clone())
            .size_full()
            .relative()
            .role(Role::Group)
            .aria_label(if busy {
                strings.refreshing
            } else if drag >= 1. {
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
                .child(ui::drag_region(
                    self.id,
                    w,
                    cx,
                    move |_, _| {
                        (self.trigger == RefreshTrigger::Anywhere
                            || self.handle.offset().y >= px(0.))
                        .then_some(maui::DragConstraint::Direction(DragDirection::Down))
                    },
                    move |e, _, w, cx| {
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
                    .top(px(p * 52. - 40.))
                    .opacity((p * 2.).min(1.))
                    .child(if let Some(indicator) = self.indicator {
                        indicator(status, p)
                    } else if busy {
                        LoadingIndicator::new("refresh", strings.refreshing)
                            .contained()
                            .into_any_element()
                    } else {
                        LoadingIndicator::new("refresh", strings.refresh)
                            .contained()
                            .drag_progress(p)
                            .into_any_element()
                    }),
            )
        })
    }
}
