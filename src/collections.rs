use super::*;
use maui::{ScrollHandle, TouchPhase, UniformListScrollHandle};

/// The whole header toggles the panel. A controlled value permits accordions.
#[derive(maui::IntoElement)]
pub struct ExpansionTile {
    maintain: bool,
    id: ElementId,
    title: SharedString,
    expanded: bool,
    change: Change<bool>,
    children: Vec<AnyElement>,
    disabled: bool,
}
parent!(ExpansionTile);
impl ExpansionTile {
    pub fn maintain_state(mut self, enabled: bool) -> Self {
        self.maintain = enabled;
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        expanded: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            maintain: false,
            expanded,
            change: Rc::new(change),
            children: vec![],
            disabled: false,
        }
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}
impl RenderOnce for ExpansionTile {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let progress = t
            .motion
            .sample(
                (self.id.clone(), "expand"),
                u8::from(self.expanded) as f32,
                t.motion.spatial,
                w,
                cx,
            )
            .clamp(0., 1.);
        let header = ui::pressable(
            "header",
            Role::Button,
            self.title.clone(),
            self.disabled,
            move |_, w, cx| (self.change)(!self.expanded, w, cx),
        );
        let header = target(
            header,
            mix_color(c.on_surface, c.primary, progress),
            maui::transparent_black(),
            self.disabled,
            t,
        )
        .aria_expanded(self.expanded)
        .flex()
        .items_center()
        .gap(px(8.))
        .px(px(14.))
        .min_h(px(56.))
        .type_style(t.typography.title_medium)
        .child(div().min_w_0().flex_1().child(self.title))
        .child(icon_pair(
            Icon::Down.into_any_element(),
            Icon::Up.into_any_element(),
            24.,
            progress,
        ));
        column().id(self.id.clone()).w_full().child(header).when(
            self.maintain || self.expanded || progress > 0.,
            |el| {
                el.child(ui::reveal(
                    self.id,
                    maui::Axis::Vertical,
                    progress,
                    SurfaceFrame {
                        progress,
                        exiting: !self.expanded,
                    }
                    .content(column().w_full().opacity(progress).children(self.children)),
                    w,
                    cx,
                ))
            },
        )
    }
}

#[derive(maui::IntoElement)]
pub struct ExpansionPanel(ExpansionTile);
impl ExpansionPanel {
    pub fn maintain_state(mut self, enabled: bool) -> Self {
        self.0.maintain = enabled;
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        expanded: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self(ExpansionTile::new(id, title, expanded, change))
    }
}
impl ParentElement for ExpansionPanel {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(children)
    }
}
impl RenderOnce for ExpansionPanel {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let amount = t
            .motion
            .state((self.0.id.clone(), "panel"), self.0.expanded, w, cx);
        div()
            .rounded(px(t.corners.large))
            .overflow_hidden()
            .bg(t.colors.surface_container_low)
            .my(px(8. * amount))
            .border(px(amount))
            .border_color(t.colors.outline_variant.opacity(amount))
            .child(self.0)
    }
}

#[derive(maui::IntoElement)]
pub struct MaterialBanner {
    id: ElementId,
    message: SharedString,
    leading: Option<AnyElement>,
    children: Vec<AnyElement>,
}
parent!(MaterialBanner);
impl MaterialBanner {
    /// Queue this banner with other notices in the current window.
    pub fn show(
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<()>) -> Self + 'static,
    ) -> ui::Presentation<()> {
        w.enqueue_notice(cx, move |done, w, cx| {
            let t = Theme::current(w, cx);
            let frame = t.motion.transient(&done, w, cx);
            let b = w.notice_bounds();
            let origin = b.origin - w.layout_viewport_bounds().origin;
            div()
                .absolute()
                .left(origin.x)
                .top(origin.y)
                .w(b.size.width)
                .opacity(frame.progress)
                .child(frame.content(build(done)))
        })
    }
    pub fn new(id: impl Into<ElementId>, message: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            message: message.into(),
            leading: None,
            children: vec![],
        }
    }
    pub fn leading(mut self, icon: impl IntoElement) -> Self {
        self.leading = Some(icon.into_any_element());
        self
    }
    pub fn action(self, action: impl IntoElement) -> Self {
        self.child(action)
    }
}
impl RenderOnce for MaterialBanner {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let p = ui::spring_value_from(
            (self.id.clone(), "banner"),
            0.,
            1.,
            t.motion.spring(t.motion.spatial),
            w,
            cx,
        )
        .clamp(0., 1.);
        column()
            .id(self.id)
            .opacity(p)
            .relative()
            .top(px(-16. * t.motion.surface.travel(1.) * (1. - p)))
            .w_full()
            .role(Role::Status)
            .aria_label(self.message.clone())
            .p(px(16.))
            .gap(px(8.))
            .bg(t.colors.surface_container)
            .text_color(t.colors.on_surface)
            .type_style(t.typography.body_medium)
            .child(
                row()
                    .gap(px(12.))
                    .children(self.leading)
                    .child(div().flex_1().min_w_0().child(self.message)),
            )
            .when(!self.children.is_empty(), |el| {
                el.child(
                    row()
                        .justify_end()
                        .flex_wrap()
                        .gap(px(8.))
                        .children(self.children),
                )
            })
    }
}

pub struct Step {
    label: SharedString,
    body: AnyElement,
    disabled: bool,
    error: bool,
}
impl Step {
    pub fn new(label: impl Into<SharedString>, body: impl IntoElement) -> Self {
        Self {
            label: label.into(),
            body: body.into_any_element(),
            disabled: false,
            error: false,
        }
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub fn error(mut self, value: bool) -> Self {
        self.error = value;
        self
    }
}
#[derive(maui::IntoElement)]
pub struct Stepper {
    horizontal: bool,
    controls: Option<AnyElement>,
    id: ElementId,
    index: usize,
    steps: Vec<Step>,
    change: Change<usize>,
    finish: Option<Dismiss>,
}
impl Stepper {
    pub fn horizontal(mut self, value: bool) -> Self {
        self.horizontal = value;
        self
    }
    pub fn controls(mut self, controls: impl IntoElement) -> Self {
        self.controls = Some(controls.into_any_element());
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        index: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            index,
            horizontal: false,
            controls: None,
            steps: vec![],
            change: Rc::new(change),
            finish: None,
        }
    }
    pub fn step(mut self, step: Step) -> Self {
        self.steps.push(step);
        self
    }
    pub fn on_finish(mut self, finish: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.finish = Some(Box::new(finish));
        self
    }
}
impl RenderOnce for Stepper {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let strings = *MaterialStrings::current(w, cx);
        let current = self.index.min(self.steps.len().saturating_sub(1));
        let prev = self.steps.iter().take(current).rposition(|s| !s.disabled);
        let next = self
            .steps
            .iter()
            .enumerate()
            .skip(current + 1)
            .find(|(_, s)| !s.disabled)
            .map(|(i, _)| i);
        let mut root = column().id(self.id.clone()).w_full().gap(px(4.));
        let mut controls_slot = self.controls;
        let mut headers = row().id("steps").w_full().overflow_x_scroll();
        let mut finish = self.finish;
        for (i, step) in self.steps.into_iter().enumerate() {
            let change = self.change.clone();
            let reached = w.with_id(self.id.clone(), |w| {
                t.motion.state(("step", i), i <= current, w, cx)
            });
            let marker = if step.error {
                c.error
            } else {
                mix_color(c.outline, c.primary, reached)
            };
            let header = ui::pressable(
                i,
                Role::Button,
                step.label.clone(),
                step.disabled,
                move |_, w, cx| change(i, w, cx),
            );
            let header = target(
                header,
                c.on_surface,
                maui::transparent_black(),
                step.disabled,
                t,
            )
            .flex()
            .items_center()
            .gap(px(12.))
            .px(px(8.))
            .min_h(px(48.))
            .aria_expanded(i == current)
            .aria_selected(i == current)
            .aria_invalid(step.error)
            .child(
                center()
                    .size(px(28.))
                    .rounded_full()
                    .bg(marker)
                    .text_color(if step.error { c.on_error } else { c.on_primary })
                    .child(if step.error {
                        "!".to_owned()
                    } else if i < current {
                        "✓".to_owned()
                    } else {
                        (i + 1).to_string()
                    }),
            )
            .child(step.label);
            if self.horizontal {
                headers = headers.child(header.flex_none())
            } else {
                root = root.child(header)
            }
            if i == current {
                let back = self.change.clone();
                let advance = back.clone();
                let done = finish.take();
                let controls = row()
                    .flex_wrap()
                    .gap(px(8.))
                    .when_some(prev, |el, p| {
                        el.child(
                            Button::new("back", strings.previous_item)
                                .style(ButtonStyle::Text)
                                .on_click(move |_, w, cx| back(p, w, cx)),
                        )
                    })
                    .when(next.is_some() || done.is_some(), |el| {
                        el.child(
                            Button::new(
                                "continue",
                                if next.is_some() {
                                    strings.next_item
                                } else {
                                    strings.confirm
                                },
                            )
                            .disabled(step.error || step.disabled)
                            .on_click(move |_, w, cx| {
                                if let Some(j) = next {
                                    advance(j, w, cx)
                                } else if let Some(ref f) = done {
                                    f(w, cx)
                                }
                            }),
                        )
                    });
                let p = w.with_id(self.id.clone(), |w| {
                    ui::spring_value_from(
                        ("step-body", i),
                        0.,
                        1.,
                        t.motion.spring(t.motion.slow_effects),
                        w,
                        cx,
                    )
                });
                root = root.child(
                    column()
                        .opacity(p.clamp(0., 1.))
                        .when(!self.horizontal, |el| {
                            el.ml(px(22.)).pl(px(24.)).border_l_1()
                        })
                        .border_color(c.outline_variant)
                        .gap(px(8.))
                        .child(step.body)
                        .child(
                            controls_slot
                                .take()
                                .unwrap_or_else(|| controls.into_any_element()),
                        ),
                );
            }
        }
        if self.horizontal {
            column().w_full().child(headers).child(root)
        } else {
            column().w_full().child(root)
        }
    }
}

/// A focusable read-only editor, including keyboard selection and copy.
#[derive(maui::IntoElement)]
pub struct SelectableText {
    id: ElementId,
    text: String,
    lines: usize,
}
impl SelectableText {
    pub fn new(id: impl Into<ElementId>, text: impl Into<String>) -> Self {
        let text = text.into();
        let lines = text.lines().count().max(1);
        Self {
            id: id.into(),
            text,
            lines,
        }
    }
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }
}
impl RenderOnce for SelectableText {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let style = t.typography.body_medium;
        div()
            .w_full()
            .h(px(style.line_height * self.lines as f32))
            .type_style(style)
            .text_color(t.colors.on_surface)
            .child(
                ui::TextField::new(self.id, self.text, |_, _| {})
                    .multiline(true)
                    .read_only(true)
                    .edit_labels(MaterialStrings::current(w, cx).edit_menu)
                    .style(ui::TextFieldStyle {
                        accent: t.colors.primary,
                        selection: t.colors.primary.opacity(0.25),
                        placeholder: t.colors.on_surface_variant,
                    }),
            )
    }
}

#[derive(Clone, Copy)]
struct RowDrag {
    source: usize,
    destination: usize,
    grab: f32,
    position: f32,
}

#[derive(Clone, Default)]
struct RowLayout {
    auto: ui::EdgeAutoScroll,
    handle: UniformListScrollHandle,
    drag: Option<RowDrag>,
    // Positions in row units, retained only for visible rows.
    tracks: Rc<std::cell::RefCell<std::collections::HashMap<usize, ui::SpringTrack>>>,
}

// The inverse permutation is the same move with the endpoints exchanged.
fn moved_index(i: usize, from: usize, to: usize) -> usize {
    if i == from {
        to
    } else if from < i && i <= to {
        i - 1
    } else if to <= i && i < from {
        i + 1
    } else {
        i
    }
}

type Reorder = Rc<dyn Fn(usize, usize, &mut Window, &mut App)>;
type RowBuilder = Box<dyn Fn(usize, &mut Window, &mut App) -> AnyElement>;

#[derive(Clone)]
struct RowMetrics {
    height: f32,
    edges: Option<Rc<[f32]>>,
}
impl RowMetrics {
    fn top(&self, i: usize) -> f32 {
        self.edges
            .as_ref()
            .and_then(|v| v.get(i))
            .copied()
            .unwrap_or(i as f32 * self.height)
    }
    fn height(&self, i: usize) -> f32 {
        self.top(i + 1) - self.top(i)
    }
    fn index(&self, y: f32, count: usize) -> usize {
        self.edges
            .as_ref()
            .map_or_else(
                || (y / self.height).floor() as usize,
                |v| v.partition_point(|v| *v <= y).saturating_sub(1),
            )
            .min(count.saturating_sub(1))
    }
}
/// Rows with drag handles. Move a focused handle with Up/Down.
/// The destination is the final index after removing the original item.
#[derive(maui::IntoElement)]
pub struct ReorderableListView {
    key: Option<Box<dyn Fn(usize) -> ElementId>>,
    start: Option<Change<usize>>,
    end: Option<Change<Option<usize>>>,
    proxy: Option<RowBuilder>,
    edges: Option<Rc<[f32]>>,
    id: ElementId,
    count: usize,
    height: f32,
    build: RowBuilder,
    reorder: Reorder,
}
impl ReorderableListView {
    pub fn row_key(mut self, key: impl Fn(usize) -> ElementId + 'static) -> Self {
        self.key = Some(Box::new(key));
        self
    }
    pub fn on_start(mut self, f: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.start = Some(Rc::new(f));
        self
    }
    /// Reports the final index, or None if the gesture was cancelled.
    pub fn on_end(mut self, f: impl Fn(Option<usize>, &mut Window, &mut App) + 'static) -> Self {
        self.end = Some(Rc::new(f));
        self
    }
    pub fn proxy<E: IntoElement>(
        mut self,
        f: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
    ) -> Self {
        self.proxy = Some(Box::new(move |i, w, cx| f(i, w, cx).into_any_element()));
        self
    }
    pub fn row_heights(mut self, heights: impl IntoIterator<Item = f32>) -> Self {
        let mut edges = vec![0.];
        for h in heights {
            edges.push(edges.last().unwrap() + h.max(44.))
        }
        assert_eq!(edges.len(), self.count + 1, "one height per row");
        self.edges = Some(edges.into());
        self
    }
    pub fn new<E: IntoElement>(
        id: impl Into<ElementId>,
        count: usize,
        height: f32,
        build: impl Fn(usize, &mut Window, &mut App) -> E + 'static,
        reorder: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            count,
            edges: None,
            key: None,
            start: None,
            end: None,
            proxy: None,
            height: height.max(44.),
            build: Box::new(move |i, w, cx| build(i, w, cx).into_any_element()),
            reorder: Rc::new(reorder),
        }
    }
}
impl RenderOnce for ReorderableListView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let name = MaterialStrings::current(w, cx).reorder;
        let state = w.use_keyed_state((self.id.clone(), "reorder"), cx, |_, _| {
            RowLayout::default()
        });
        let metrics = RowMetrics {
            height: self.height,
            edges: self.edges,
        };
        let variable = metrics.edges.as_ref().map(|edges| {
            let list = w.use_keyed_state((self.id.clone(), "variable"), cx, |_, _| {
                (
                    edges.clone(),
                    maui::ListState::new(self.count, maui::ListAlignment::Top, px(120.)),
                )
            });
            list.update(cx, |(old, state), _| {
                if old != edges {
                    let pos = state.logical_scroll_top();
                    state.reset(self.count);
                    if pos.item_ix < self.count {
                        state.scroll_to(pos)
                    }
                    *old = edges.clone();
                }
                state.clone()
            })
        });
        let scroll = variable
            .as_ref()
            .map(ui::ScrollPosition::from)
            .unwrap_or_else(|| {
                ui::ScrollPosition::from(&state.read(cx).handle.0.borrow().base_handle)
            });
        if state.read(cx).drag.is_some() {
            state.update(cx, |s, cx| {
                let delta = s.auto.tick(scroll.clone(), w, cx);
                if let Some(d) = &mut s.drag {
                    if d.source >= self.count {
                        s.drag = None;
                        s.auto.stop();
                        return;
                    }
                    d.position = (d.position - f32::from(delta)).clamp(
                        0.,
                        (metrics.top(self.count) - metrics.height(d.source)).max(0.),
                    );
                    d.destination = metrics.index(d.position + d.grab, self.count);
                }
            });
        }
        let RowLayout {
            auto: _,
            handle,
            drag,
            tracks,
        } = state.read(cx).clone();
        let gesture = metrics.clone();
        let previous = tracks.take();
        let active_tracks = tracks.clone();
        let owner = w.current_view();
        let reorder: Reorder = Rc::new(move |from, to, w, cx| {
            // The owner commits immediately. Keep each spring with the same
            // item as its logical index changes, including rapid key repeats.
            let rows = active_tracks.take();
            *active_tracks.borrow_mut() = rows
                .into_iter()
                .map(|(i, track)| (moved_index(i, from, to), track))
                .collect();
            (self.reorder)(from, to, w, cx);
            cx.notify(owner);
        });
        let commit = reorder.clone();
        let h = self.height;
        let count = self.count;
        let drag = drag.filter(|d| d.source < count && d.destination < count);
        let rtl = w.system_preferences().right_to_left;
        let region = ui::drag_region(
            self.id.clone(),
            w,
            cx,
            move |b, p| {
                let handle = if rtl {
                    p.x <= b.left() + px(48.)
                } else {
                    p.x >= b.right() - px(48.)
                };
                (handle && count > 0).then_some(maui::DragConstraint::Axis(maui::Axis::Vertical))
            },
            move |e, b, w, cx| {
                if count == 0 {
                    return;
                }
                let row_at = |y| f32::from(y - b.top() - scroll.offset().y);
                let index = |row: f32| gesture.index(row, count);
                let start = row_at(e.start_position.y);
                let starting = state.read(cx).drag.is_none();
                let (src, grab) = state.read(cx).drag.map_or_else(
                    || (index(start), start - gesture.top(index(start))),
                    |d| (d.source, d.grab),
                );
                let active = e.phase == TouchPhase::Moved;
                if active
                    && starting
                    && let Some(begin) = &self.start
                {
                    begin(src, w, cx)
                }
                let row = row_at(e.position.y);
                let dst = index(row);
                state.update(cx, |s, cx| {
                    if active {
                        s.auto
                            .update(e.position.y - b.top(), b.size.height, px(28.), h * 12., cx);
                    } else {
                        s.auto.stop()
                    }
                    s.drag = active.then_some(RowDrag {
                        source: src,
                        destination: dst,
                        grab,
                        position: (row - grab)
                            .clamp(0., (gesture.top(count) - gesture.height(src)).max(0.)),
                    });
                    cx.notify()
                });
                if e.phase == TouchPhase::Ended && src != dst && src < count {
                    commit(src, dst, w, cx)
                }
                if matches!(e.phase, TouchPhase::Ended | TouchPhase::Cancelled)
                    && let Some(end) = &self.end
                {
                    end((e.phase == TouchPhase::Ended).then_some(dst), w, cx);
                }
            },
        );
        let build = move |slot: usize, w: &mut Window, cx: &mut App| {
            // Build the row that belongs in this visible slot. The dragged
            // item stays in view even after its original slot scrolls away.
            let i = drag.map_or(slot, |d| moved_index(slot, d.destination, d.source));
            let grabbed = drag.filter(|d| d.source == i);
            let mut track = previous
                .get(&i)
                .copied()
                .unwrap_or_else(|| ui::SpringTrack::new(metrics.top(slot)));
            let position = if let Some(d) = grabbed {
                track.set(d.position, 0.);
                d.position
            } else {
                track.sample(metrics.top(slot), t.motion.spring(t.motion.spatial), w, cx)
            };
            tracks.borrow_mut().insert(i, track);
            let offset = px(position - metrics.top(slot));
            let key = self
                .key
                .as_ref()
                .map_or_else(|| ElementId::from(i), |key| key(i));
            let focus = w
                .use_keyed_state((key.clone(), "reorder-focus"), cx, |_, cx| {
                    cx.focus_handle().tab_stop(true)
                })
                .read(cx)
                .clone();
            let content = if let Some(proxy) = self.proxy.as_ref().filter(|_| grabbed.is_some()) {
                proxy(i, w, cx)
            } else {
                (self.build)(i, w, cx)
            };
            let reorder = reorder.clone();
            let item = row()
                .id(key)
                .h(px(metrics.height(slot)))
                .w_full()
                .when(grabbed.is_some(), |el| el.bg(t.colors.secondary_container))
                .child(div().flex_1().min_w_0().child(content))
                .child(
                    center()
                        .id("handle")
                        .role(Role::Slider)
                        .aria_label(format!("{name} {}", i + 1))
                        .aria_value(format!("{} / {count}", i + 1))
                        .aria_numeric_value((i + 1) as f64)
                        .aria_numeric_value_step(1.)
                        .aria_min_numeric_value(1.)
                        .aria_max_numeric_value(count as f64)
                        .when(i > 0, |el| {
                            let earlier = reorder.clone();
                            el.on_a11y_action(maui::AccessibleAction::Decrement, move |_, w, cx| {
                                earlier(i, i - 1, w, cx)
                            })
                        })
                        .when(i + 1 < count, |el| {
                            let later = reorder.clone();
                            el.on_a11y_action(maui::AccessibleAction::Increment, move |_, w, cx| {
                                later(i, i + 1, w, cx)
                            })
                        })
                        .track_focus(&focus)
                        .size(px(48.))
                        .focus_visible(|s| s.bg(t.colors.secondary_container))
                        .on_key_down(move |e, w, cx| {
                            let to = match e.keystroke.key.as_str() {
                                "up" if i > 0 => i - 1,
                                "down" if i + 1 < count => i + 1,
                                _ => return,
                            };
                            w.prevent_default();
                            cx.stop_propagation();
                            reorder(i, to, w, cx)
                        })
                        .child(Icon::Menu),
                );
            ui::translate(item, move |_| maui::point(px(0.), offset))
        };
        let list = if let Some(list) = variable {
            ListView::variable("list", &list, build).into_any_element()
        } else {
            ListView::new("list", count, build)
                .track(&handle)
                .into_any_element()
        };
        div()
            .id(self.id)
            .size_full()
            .relative()
            .child(region)
            .child(list)
    }
}

/// How the background moves while the flexible space collapses.
#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CollapseMode {
    #[default]
    Pin,
    Parallax,
    Scroll,
}

/// A flexible header that shrinks to its pinned toolbar as the body scrolls.
#[derive(maui::IntoElement)]
pub struct FlexibleSpaceBar {
    mode: CollapseMode,
    background: AnyElement,
    height: f32,
}
impl FlexibleSpaceBar {
    pub fn new(background: impl IntoElement, height: f32) -> Self {
        Self {
            mode: CollapseMode::default(),
            background: background.into_any_element(),
            height: height.max(0.),
        }
    }
    pub fn collapse_mode(mut self, mode: CollapseMode) -> Self {
        self.mode = mode;
        self
    }
    fn clipped(self, offset: f32) -> Div {
        let shift = offset.clamp(0., self.height)
            * match self.mode {
                CollapseMode::Pin => 0.,
                CollapseMode::Parallax => 0.5,
                CollapseMode::Scroll => 1.,
            };
        let height = (self.height - offset).max(0.);
        div()
            .flex_none()
            .w_full()
            .h(px(height))
            .overflow_hidden()
            .child(
                div()
                    .relative()
                    .flex_none()
                    .w_full()
                    .h(px(self.height.max(height)))
                    .top(px(-shift))
                    .child(self.background),
            )
    }
}
impl RenderOnce for FlexibleSpaceBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.clipped(0.)
    }
}
/// A collapsible toolbar. In a [NestedScrollView], the flexible space and
/// expanded title consume the gesture before the body starts scrolling.
#[derive(maui::IntoElement)]
pub struct SliverAppBar {
    bar: AppBar,
    space: Option<FlexibleSpaceBar>,
    stretch: bool,
    handle: Option<ScrollHandle>,
    pinned: bool,
    floating: bool,
    snap: bool,
}
impl SliverAppBar {
    pub fn new(bar: AppBar) -> Self {
        Self {
            bar,
            space: None,
            stretch: false,
            handle: None,
            pinned: true,
            floating: false,
            snap: false,
        }
    }
    pub fn flexible_space(mut self, space: FlexibleSpaceBar) -> Self {
        self.space = Some(space);
        self
    }
    /// Stretch the flexible space on a downward pull at the top of a
    /// NestedScrollView. The background returns to its resting size on release.
    pub fn stretch(mut self, enabled: bool) -> Self {
        self.stretch = enabled;
        self
    }
    /// Follow an external viewport when used outside a NestedScrollView.
    pub fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
    /// Keep the compact toolbar visible at maximum collapse (default true).
    pub fn pinned(mut self, pinned: bool) -> Self {
        self.pinned = pinned;
        self
    }
    /// Reveal the header as soon as the user reverses direction.
    pub fn floating(mut self, floating: bool) -> Self {
        self.floating = floating;
        self
    }
    /// Finish the last motion after input stops, even for wheels with no end event.
    pub fn snap(mut self, snap: bool) -> Self {
        self.snap = snap;
        self
    }

    fn extent(&self) -> f32 {
        self.bar.expanded_height() + self.space.as_ref().map_or(0., |s| s.height)
            - if self.pinned { 64. } else { 0. }
    }
    fn build(mut self, offset: f32) -> Div {
        let bottom = self.bar.take_bottom();
        let space = self.space.as_ref().map_or(0., |s| s.height);
        let bar_offset = (offset - space).max(0.);
        let bar_height = self.bar.expanded_height();
        let visible = (bar_height - bar_offset).max(0.);
        column()
            .w_full()
            .flex_none()
            .overflow_hidden()
            .child(
                div()
                    .flex_none()
                    .w_full()
                    .h(px(visible))
                    .overflow_hidden()
                    .child(
                        div()
                            .relative()
                            .top(px((visible - 64.).min(0.)))
                            .child(self.bar.collapse(bar_offset)),
                    ),
            )
            .when_some(self.space, |el, s| {
                // Dampen the displayed stretch without losing scroll distance.
                el.child(s.clipped(if offset < 0. { offset * 0.5 } else { offset }))
            })
            .children(bottom)
    }
}

#[derive(Default)]
struct HeaderMotion {
    offset: f32,
    previous: f32,
    settle: Option<maui::Task<()>>,
    animation: Option<(maui::Instant, f32, bool)>,
}
impl HeaderMotion {
    fn move_to(&mut self, next: f32, extent: f32, snap: bool, cx: &mut maui::Context<Self>) {
        let next = next.min(extent);
        if next == self.offset {
            return;
        }
        let collapsing = next > 0. && next > self.offset;
        self.offset = next;
        self.animation = None;
        self.settle = (next < 0. || (snap && next > 0. && next < extent)).then(|| {
            cx.spawn(async move |this, cx| {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(100))
                    .await;
                let _ = this.update(cx, |s, cx| {
                    s.animation = Some((cx.background_executor().now(), s.offset, collapsing));
                    cx.notify()
                });
            })
        });
    }
    fn sample(
        &mut self,
        extent: f32,
        stretch: f32,
        snap: bool,
        w: &mut Window,
        cx: &mut App,
    ) -> f32 {
        if (self.offset >= 0. && !snap) || (self.offset < 0. && stretch == 0.) {
            self.animation = None;
            self.settle = None
        }
        if let Some((start, from, collapsing)) = self.animation {
            let elapsed = cx
                .background_executor()
                .now()
                .saturating_duration_since(start)
                .as_secs_f32();
            let t = if Theme::current(w, cx).motion.is_disabled() {
                1.
            } else {
                (elapsed / 0.18).min(1.)
            };
            let to = if collapsing { extent } else { 0. };
            self.offset = to + (from - to) * (1. - t).powi(3);
            if t < 1. {
                w.request_animation_frame()
            } else {
                self.animation = None
            }
        }
        self.offset = self.offset.clamp(-stretch, extent);
        self.offset
    }
}
impl RenderOnce for SliverAppBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state((self.bar.id.clone(), "header"), cx, |_, _| {
            HeaderMotion::default()
        });
        let extent = self.extent();
        let y = self
            .handle
            .as_ref()
            .map_or(0., |h| (-f32::from(h.offset().y)).max(0.));
        let offset = state.update(cx, |s, cx| {
            if s.previous != y {
                let next = if self.floating {
                    s.offset + y - s.previous
                } else {
                    y
                };
                s.previous = y;
                s.move_to(next.max(0.), extent, self.snap, cx);
            }
            s.sample(extent, 0., self.snap, w, cx)
        });
        self.build(offset)
    }
}

#[derive(maui::IntoElement)]
pub struct NestedScrollView {
    id: ElementId,
    header: SliverAppBar,
    children: Vec<AnyElement>,
    handle: Option<ScrollHandle>,
}
parent!(NestedScrollView);
impl NestedScrollView {
    pub fn new(id: impl Into<ElementId>, header: SliverAppBar) -> Self {
        Self {
            id: id.into(),
            header,
            children: vec![],
            handle: None,
        }
    }
    /// Attach the active body's handle. Replacing it preserves the header
    /// position, allowing tab bodies to keep independent scroll positions.
    pub fn track(mut self, handle: &ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
}
impl RenderOnce for NestedScrollView {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let handle = self.handle.unwrap_or_else(|| {
            w.use_keyed_state((self.id.clone(), "body"), cx, |_, _| ScrollHandle::new())
                .read(cx)
                .clone()
        });
        let state = w.use_keyed_state((self.id.clone(), "header"), cx, |_, _| {
            HeaderMotion::default()
        });
        let extent = self.header.extent();
        let (floating, snap) = (self.header.floating, self.header.snap);
        let stretch = if self.header.stretch && !Theme::current(w, cx).motion.is_disabled() {
            self.header.space.as_ref().map_or(0., |space| space.height)
        } else {
            0.
        };
        let offset = state.update(cx, |s, cx| s.sample(extent, stretch, snap, w, cx));
        let link = ui::ScrollCoordinator::new(&handle, move |body, delta, _, cx| {
            let delta = f32::from(delta);
            state.update(cx, |s, cx| {
                let old = s.offset;
                // A floating toolbar can expand before the body reaches its top.
                // Only the distance left after both may stretch the background.
                let available = if delta > 0. {
                    let reveal = if floating { old.clamp(0., delta) } else { 0. };
                    (delta + f32::from(body)).max(reveal)
                } else {
                    delta
                };
                s.move_to((old - available).max(-stretch), extent, snap, cx);
                px(delta + (s.offset - old))
            })
        });
        let header_link = link.clone();
        column()
            .id(self.id)
            .size_full()
            .child(
                self.header
                    .build(offset)
                    .on_scroll(move |e, w, cx| header_link.scroll(e, w, cx)),
            )
            .child(
                div().flex_1().min_h_0().child(
                    link.scope(
                        ScrollView::new("body")
                            .track(&handle)
                            .children(self.children),
                    ),
                ),
            )
    }
}

/// A controlled accordion. Each panel retains its own stable element id.
#[derive(maui::IntoElement)]
pub struct ExpansionPanelList {
    id: ElementId,
    active: Option<usize>,
    change: Change<Option<usize>>,
    panels: Vec<ExpansionPanel>,
}
impl ExpansionPanelList {
    pub fn new(
        id: impl Into<ElementId>,
        active: Option<usize>,
        change: impl Fn(Option<usize>, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            active,
            change: Rc::new(change),
            panels: vec![],
        }
    }
    pub fn panel(
        mut self,
        key: impl Into<ElementId>,
        title: impl Into<SharedString>,
        body: impl IntoElement,
    ) -> Self {
        let change = self.change.clone();
        let index = self.panels.len();
        self.panels.push(
            ExpansionPanel::new(
                key,
                title,
                self.active == Some(index),
                move |open, w, cx| change(open.then_some(index), w, cx),
            )
            .maintain_state(true)
            .child(body),
        );
        self
    }
}
impl RenderOnce for ExpansionPanelList {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        column().id(self.id).w_full().children(self.panels)
    }
}
