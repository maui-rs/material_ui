use super::*;
use maui::{Pixels, Point};
use std::time::Duration;

/// Mount conditionally. Both Escape and system back request dismissal.
#[derive(maui::IntoElement)]
pub struct Dialog {
    frame: Option<SurfaceFrame>,
    id: ElementId,
    title: SharedString,
    children: Vec<AnyElement>,
    actions: Vec<AnyElement>,
    dismiss: Dismiss,
    outside: bool,
}
parent!(Dialog);
impl Dialog {
    pub fn new(
        id: impl Into<ElementId>,
        title: impl Into<SharedString>,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            frame: None,
            children: Vec::new(),
            actions: Vec::new(),
            dismiss: Box::new(dismiss),
            outside: true,
        }
    }
    /// Add the dialog's main message as screen-reader accessible text.
    /// Use child for custom content such as form controls.
    pub fn message(self, message: impl Into<SharedString>) -> Self {
        self.child(maui::Text::new("message".into(), message.into()))
    }
    pub fn action(mut self, a: impl IntoElement) -> Self {
        self.actions.push(a.into_any_element());
        self
    }
    pub fn dismiss_outside(mut self, value: bool) -> Self {
        self.outside = value;
        self
    }
}
impl RenderOnce for Dialog {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let size = w.fully_visible_bounds().size;
        let width =
            (size.width - px(32.)).clamp(px(1.), px(t.dialogs.max_width.unwrap_or(440.).max(1.)));
        let height = (size.height - px(32.)).max(px(1.));
        let panel = column()
            .w(width)
            .max_h(height)
            .bg(t.dialogs.background.unwrap_or(c.surface_container_high))
            .text_color(c.on_surface)
            .rounded(px(t.dialogs.radius.unwrap_or(t.corners.extra_large)))
            .p(px(24.))
            .gap(px(16.))
            .when(t.elevation, |el| el.shadow_lg())
            .child(
                div()
                    .type_style(t.typography.title_large)
                    .child(self.title.clone()),
            )
            .child(
                column()
                    .id("body")
                    .min_h_0()
                    .gap(px(8.))
                    .overflow_y_scroll()
                    .text_color(c.on_surface_variant)
                    .type_style(t.typography.body_large)
                    .children(self.children),
            )
            .when(!self.actions.is_empty(), |el| {
                el.child(
                    row()
                        .flex_wrap()
                        .justify_end()
                        .gap(px(8.))
                        .children(self.actions),
                )
            });
        let frame = self.frame.unwrap_or_else(|| SurfaceFrame {
            progress: ui::spring_value_from(
                (self.id.clone(), "dialog-enter"),
                0.,
                1.,
                t.motion.spring(t.motion.spatial),
                w,
                cx,
            ),
            exiting: false,
        });
        let modal = ui::Modal::new(self.id, self.title, panel, self.dismiss)
            .scrim(t.colors.scrim.opacity(frame.progress.clamp(0., 1.)))
            .dismiss_outside(self.outside);
        frame.floating(modal, t.motion, 0.06)
    }
}

#[derive(maui::IntoElement)]
pub struct BottomSheet {
    stops: Vec<f32>,
    motion: Option<MotionScheme>,
    drag: bool,
    id: ElementId,
    label: SharedString,
    children: Vec<AnyElement>,
    dismiss: Dismiss,
}
parent!(BottomSheet);
#[derive(Default)]
struct SheetDrag {
    index: usize,
    initial: Option<f32>,
    grabbed: bool,
    track: std::cell::Cell<Option<ui::SpringTrack>>,
    speed: ui::DragVelocity,
    scroll: maui::ScrollHandle,
}
impl BottomSheet {
    pub fn show<T: 'static>(
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> Self + 'static,
    ) -> ui::Presentation<T> {
        w.present_surface(cx, move |answer, w, cx| {
            build(answer.clone(), w, cx).render_sheet(Some(&answer), w, cx)
        })
    }
    /// Override entrance, dismissal and detent motion for this sheet.
    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.motion = Some(motion);
        self
    }
    /// Heights as fractions of the available window. Start at the shortest stop.
    pub fn detents(mut self, heights: impl IntoIterator<Item = f32>) -> Self {
        self.stops = heights
            .into_iter()
            .filter(|h| *h > 0. && *h <= 1.)
            .collect();
        self.stops.sort_by(f32::total_cmp);
        self.stops.dedup();
        self
    }
    pub fn draggable(mut self, enabled: bool) -> Self {
        self.drag = enabled;
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
            stops: vec![],
            motion: None,
            drag: true,
            dismiss: Box::new(dismiss),
        }
    }
}
impl RenderOnce for BottomSheet {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_sheet::<()>(None, w, cx)
    }
}
impl BottomSheet {
    fn render_sheet<T>(
        self,
        response: Option<&ui::Response<T>>,
        w: &mut Window,
        cx: &mut App,
    ) -> ui::Modal {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let visible = w.fully_visible_bounds();
        let size = visible.size;
        let motion = t.motion.resolve(self.motion);
        let state = w.use_keyed_state((self.id.clone(), "sheet-drag"), cx, |_, _| {
            SheetDrag::default()
        });
        let enter = if state.read(cx).grabbed {
            None
        } else {
            motion.entry()
        };
        let frame = if let Some(response) = response {
            SurfaceFrame {
                progress: response.transition(enter, motion.spring(motion.spatial), w, cx),
                exiting: response.is_closing(),
            }
        } else {
            SurfaceFrame {
                progress: ui::spring_value_from(
                    (self.id.clone(), "sheet-enter"),
                    0.,
                    1.,
                    enter,
                    w,
                    cx,
                ),
                exiting: false,
            }
        };
        let snapshot = state.read(cx);
        let scroll = snapshot.scroll.clone();
        let index = snapshot.index.min(self.stops.len().saturating_sub(1));
        let available = f32::from(size.height);
        // With detents the track is the visible height. For intrinsic content
        // it is a signed displacement from the naturally laid-out position.
        let target = self.stops.get(index).map_or(0., |v| available * *v);
        let mut track = snapshot
            .track
            .get()
            .unwrap_or_else(|| ui::SpringTrack::new(target));
        let position = if snapshot.initial.is_some() || frame.exiting {
            track.state().position
        } else {
            track.sample(target, motion.spring(motion.spatial), w, cx)
        };
        snapshot.track.set(Some(track));
        let height = self
            .stops
            .first()
            .map(|min| px(position.clamp(available * min, available)));
        let offset = (height.map_or(0., f32::from) - position).max(0.);
        let dismiss: WindowCallback = Rc::from(self.dismiss);
        let close = dismiss.clone();
        let inner = scroll.clone();
        let panel = column()
            .relative()
            .w(size.width.min(px(640.)))
            .max_h(if height.is_some() {
                size.height
            } else {
                size.height * 0.88
            })
            .when_some(height, |el, h| el.h(h))
            .top(px(offset * frame.progress.clamp(0., 1.)))
            .when(self.drag, |el| {
                el.child(ui::drag_region(
                    self.id.clone(),
                    w,
                    cx,
                    move |b, p| {
                        if p.y - b.top() < px(42.) {
                            Some(maui::DragConstraint::Axis(maui::Axis::Vertical))
                        } else if inner.offset().y >= px(0.) {
                            Some(maui::DragConstraint::Direction(maui::DragDirection::Down))
                        } else {
                            None
                        }
                    },
                    move |e, b, w, cx| {
                        let dy = f32::from(e.position.y - e.start_position.y);
                        let dismiss = state.update(cx, |s, cx| {
                            // Take over at the actual on-screen edge, including
                            // any uncompleted entrance or previous snap.
                            let start = *s.initial.get_or_insert_with(|| {
                                if !s.grabbed && frame.progress < 1. {
                                    let shown = f32::from(visible.bottom() - b.top());
                                    if self.stops.is_empty() {
                                        shown - f32::from(b.size.height)
                                    } else {
                                        shown
                                    }
                                } else {
                                    position
                                }
                            });
                            s.grabbed = true;
                            let velocity = s
                                .speed
                                .sample(cx.background_executor().now(), dy)
                                .clamp(-2500., 2500.);
                            let mut current = ui::SpringTrack::new(start);
                            let natural = self.stops.is_empty();
                            let extent = f32::from(b.size.height);
                            let next = if natural {
                                (start - dy).clamp(-extent, 0.)
                            } else {
                                (start - dy).clamp(0., available)
                            };
                            current.set(
                                next,
                                if e.phase == maui::TouchPhase::Ended {
                                    -velocity
                                } else {
                                    0.
                                },
                            );
                            s.track.set(Some(current));
                            cx.notify();
                            if e.phase == maui::TouchPhase::Moved {
                                return false;
                            }
                            s.initial = None;
                            s.speed = ui::DragVelocity::default();
                            if e.phase != maui::TouchPhase::Ended {
                                return false;
                            }
                            let projected = next - velocity * 0.12;
                            if natural {
                                return projected < -extent * 0.38;
                            }
                            if projected < self.stops[0] * available * 0.5 {
                                return true;
                            }
                            s.index = self
                                .stops
                                .iter()
                                .enumerate()
                                .min_by(|a, b| {
                                    (*a.1 * available - projected)
                                        .abs()
                                        .total_cmp(&(*b.1 * available - projected).abs())
                                })
                                .unwrap()
                                .0;
                            false
                        });
                        if dismiss {
                            close(w, cx)
                        }
                    },
                ))
            })
            .bg(c.surface_container)
            .text_color(c.on_surface)
            .rounded_t(px(t.corners.extra_large))
            .p(px(20.))
            .gap(px(12.))
            .when(self.drag, |el| {
                el.child(center().child(div().w(px(32.)).h(px(4.)).rounded_full().bg(c.outline)))
            })
            .child(
                column()
                    .id("sheet")
                    .track_scroll(&scroll)
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(12.))
                    .children(self.children),
            );
        let modal = ui::Modal::new(self.id, self.label, panel, move |w, cx| dismiss(w, cx))
            .placement(ui::ModalPlacement::Bottom);
        frame.apply(modal, t, motion, maui::point(0., 1.))
    }
}

/// A modal popup anchored to a position in window coordinates.
#[derive(maui::IntoElement)]
pub struct Menu {
    frame: Option<SurfaceFrame>,
    id: ElementId,
    label: SharedString,
    position: Point<Pixels>,
    items: Vec<(SharedString, bool, Action)>,
    dismiss: WindowCallback,
}
impl Menu {
    pub fn show<T: 'static>(
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> Self + 'static,
    ) -> ui::Presentation<T> {
        w.present_surface(cx, move |answer, w, cx| {
            let mut menu = build(answer.clone(), w, cx);
            let motion = Theme::current(w, cx).motion;
            menu.frame = Some(motion.transient(&answer, w, cx));
            menu
        })
    }
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        position: Point<Pixels>,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            position,
            frame: None,
            items: Vec::new(),
            dismiss: Rc::new(dismiss),
        }
    }
    pub fn item(
        mut self,
        label: impl Into<SharedString>,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.items.push((label.into(), false, Box::new(action)));
        self
    }
    pub fn disabled_item(mut self, label: impl Into<SharedString>) -> Self {
        self.items
            .push((label.into(), true, Box::new(|_, _, _| {})));
        self
    }
}
impl RenderOnce for Menu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let size = w.fully_visible_bounds().size;
        let menu =
            column()
                .id("items")
                .min_w(size.width.min(px(180.)))
                .max_w(size.width)
                .max_h(size.height)
                .overflow_y_scroll()
                .bg(c.surface_container_high)
                .p(px(4.))
                .rounded(px(t.corners.small))
                .when(t.elevation, |el| el.shadow_md())
                .on_key_down(|e, w, cx| {
                    match e.keystroke.key.as_str() {
                        "down" => w.focus_next(cx),
                        "up" => w.focus_prev(cx),
                        _ => return,
                    }
                    w.prevent_default();
                    cx.stop_propagation()
                })
                .children(self.items.into_iter().enumerate().map(
                    |(i, (label, disabled, action))| {
                        let close = self.dismiss.clone();
                        target(
                            ui::pressable(
                                i,
                                Role::MenuItem,
                                label.clone(),
                                disabled,
                                move |e, w, cx| {
                                    action(e, w, cx);
                                    close(w, cx);
                                },
                            ),
                            c.on_surface,
                            maui::transparent_black(),
                            disabled,
                            t,
                        )
                        .rounded(px(t.corners.small))
                        .flex()
                        .items_center()
                        .min_h(px(44.))
                        .px(px(12.))
                        .child(label)
                    },
                ));
        let frame = self.frame.unwrap_or_else(|| SurfaceFrame {
            progress: ui::spring_value_from(
                (self.id.clone(), "menu-enter"),
                0.,
                1.,
                t.motion.spring(t.motion.spatial),
                w,
                cx,
            ),
            exiting: false,
        });
        let modal = ui::Modal::new(self.id, self.label, menu, move |w, cx| {
            (self.dismiss)(w, cx)
        })
        .role(Role::Menu)
        .placement(ui::ModalPlacement::At(self.position));
        frame.floating(modal, t.motion, 0.08)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TooltipTrigger {
    #[default]
    HoverAndLongPress,
    Hover,
    LongPress,
    Tap,
}
#[derive(Default)]
struct TipState {
    visible: bool,
    timer: Option<maui::Task<()>>,
}
fn show_tip(
    state: &maui::Entity<TipState>,
    delay: Duration,
    duration: Option<Duration>,
    cx: &mut App,
) {
    state.update(cx, |s, cx| {
        s.timer = Some(cx.spawn(async move |weak, cx| {
            cx.background_executor().timer(delay).await;
            if weak
                .update(cx, |s, cx| {
                    s.visible = true;
                    cx.notify()
                })
                .is_err()
            {
                return;
            }
            if let Some(duration) = duration {
                cx.background_executor().timer(duration).await;
                let _ = weak.update(cx, |s, cx| {
                    s.visible = false;
                    cx.notify()
                });
            }
        }));
    })
}

#[derive(maui::IntoElement)]
pub struct Tooltip {
    id: ElementId,
    label: SharedString,
    content: AnyElement,
    delay: Duration,
    duration: Option<Duration>,
    above: bool,
    trigger: TooltipTrigger,
}
impl Tooltip {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        content: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            content: content.into_any_element(),
            delay: Duration::from_millis(500),
            duration: None,
            above: false,
            trigger: Default::default(),
        }
    }
    pub fn delay(mut self, d: Duration) -> Self {
        self.delay = d;
        self
    }
    pub fn duration(mut self, d: Duration) -> Self {
        self.duration = Some(d);
        self
    }
    pub fn prefer_above(mut self, above: bool) -> Self {
        self.above = above;
        self
    }
    pub fn trigger(mut self, trigger: TooltipTrigger) -> Self {
        self.trigger = trigger;
        self
    }
}
impl RenderOnce for Tooltip {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state((self.id.clone(), "tip"), cx, |_, _| TipState::default());
        let t = Theme::current(w, cx);
        let visible = state.read(cx).visible;
        let opacity = t
            .motion
            .state((self.id.clone(), "tip-visibility"), visible, w, cx);
        let mut root = div()
            .id(self.id)
            .relative()
            .aria_description(self.label.clone());
        let duration = Some(self.duration.unwrap_or(Duration::from_millis(1500)));
        if matches!(
            self.trigger,
            TooltipTrigger::Hover | TooltipTrigger::HoverAndLongPress
        ) {
            let hover = state.clone();
            root = root.on_hover(move |over, _, cx| {
                if *over {
                    show_tip(&hover, self.delay, self.duration, cx)
                } else {
                    hover.update(cx, |s, cx| {
                        *s = TipState::default();
                        cx.notify()
                    })
                }
            });
        }
        if matches!(
            self.trigger,
            TooltipTrigger::LongPress | TooltipTrigger::HoverAndLongPress
        ) {
            let press = state.clone();
            root = root.child(ui::long_press_region(move |_, cx| {
                show_tip(&press, Duration::ZERO, duration, cx)
            }));
        }
        if self.trigger == TooltipTrigger::Tap {
            let tap = state.clone();
            root = root.on_mouse_down(maui::MouseButton::Left, move |_, _, cx| {
                show_tip(&tap, Duration::ZERO, duration, cx)
            })
        }
        root.child(self.content)
            .when(visible || opacity > 0., |el| {
                let style = t.typography.body_small;
                let width = (self
                    .label
                    .chars()
                    .map(|c| if c.is_ascii() { 0.62 } else { 1. })
                    .sum::<f32>()
                    * style.size
                    + 24.)
                    .min(320.)
                    .min(f32::from(w.fully_visible_bounds().size.width));
                let tip = center()
                    .id("tooltip")
                    .opacity(opacity)
                    .when(visible, |el| {
                        el.role(Role::Tooltip).aria_label(self.label.clone())
                    })
                    .type_style(style)
                    .size_full()
                    .px(px(10.))
                    .rounded(px(t.corners.small))
                    .bg(t.colors.inverse_surface)
                    .text_color(t.colors.inverse_on_surface)
                    .child(self.label);
                el.child(
                    ui::dropdown(px(style.line_height + 14.), tip)
                        .above(self.above)
                        .width(px(width))
                        .on_dismiss(move |_, cx| {
                            state.update(cx, |s, cx| {
                                *s = TipState::default();
                                cx.notify()
                            })
                        }),
                )
            })
    }
}

type SnackbarAction = (SharedString, Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>);

#[derive(maui::IntoElement)]
pub struct Snackbar {
    frame: Option<SurfaceFrame>,
    id: ElementId,
    text: SharedString,
    action: Option<SnackbarAction>,
    timeout: Option<(Duration, WindowCallback)>,
}
struct Timer {
    _task: maui::Task<()>,
}
impl Snackbar {
    pub fn new(id: impl Into<ElementId>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            text: text.into(),
            frame: None,
            action: None,
            timeout: None,
        }
    }
    pub fn action(
        mut self,
        label: impl Into<SharedString>,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some((label.into(), Rc::new(f)));
        self
    }
    /// Removing the snackbar cancels its timer. Use a new ID for a new notification.
    pub fn timeout(mut self, delay: Duration, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.timeout = Some((delay, Rc::new(f)));
        self
    }
}
impl RenderOnce for Snackbar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        if let Some((delay, f)) = self.timeout {
            w.use_keyed_state((self.id.clone(), "timeout"), cx, move |w, cx| Timer {
                _task: cx.spawn_in(w, async move |this, cx| {
                    cx.background_executor().timer(delay).await;
                    let _ = this.update_in(cx, |_, w, cx| f(w, cx));
                }),
            });
        }
        let frame = self.frame.unwrap_or_else(|| SurfaceFrame {
            progress: ui::spring_value_from(
                (self.id.clone(), "snackbar-enter"),
                0.,
                1.,
                t.motion.spring(t.motion.spatial),
                w,
                cx,
            ),
            exiting: false,
        });
        let progress = frame.progress.clamp(0., 1.);
        row()
            .id(self.id)
            .relative()
            .top(px(48. * t.motion.surface.travel(0.4) * (1. - progress)))
            .opacity(progress)
            .aria_disabled(frame.exiting)
            .role(Role::Status)
            .aria_label(self.text.clone())
            .max_w(w.fully_visible_bounds().size.width.min(px(560.)))
            .min_h(px(48.))
            .gap(px(14.))
            .px(px(16.))
            .py(px(6.))
            .rounded(px(t.corners.small))
            .type_style(t.typography.label_large)
            .bg(c.inverse_surface)
            .text_color(c.inverse_on_surface)
            .when(t.elevation, |el| el.shadow_md())
            .child(self.text)
            .when_some(self.action, |el, (text, f)| {
                el.child(
                    target(
                        ui::pressable(
                            "action",
                            Role::Button,
                            text.clone(),
                            false,
                            move |e, w, cx| f(e, w, cx),
                        ),
                        c.inverse_primary,
                        maui::transparent_black(),
                        false,
                        t,
                    )
                    .rounded(px(t.corners.small))
                    .p(px(8.))
                    .child(text),
                )
            })
    }
}

/// Build and present a confirmation without managing an open flag.
pub struct Confirmation {
    title: SharedString,
    message: Option<SharedString>,
    confirm: Option<SharedString>,
    cancel: Option<SharedString>,
}
impl Dialog {
    /// Edit a local selection and return it only when the user confirms.
    /// Cancel, Escape and outside clicks all resolve to `None`.
    ///
    /// ```no_run
    /// # use material_ui::{Date, DatePicker, Dialog};
    /// # fn pick(day: Date, w: &mut maui::Window, cx: &mut maui::App) {
    /// let result = Dialog::pick("Select date", day, w, cx, |day, change| {
    ///     DatePicker::new("calendar", day, change)
    /// });
    /// # result.detach();
    /// # }
    /// ```
    pub fn pick<T: Clone + 'static, E: IntoElement>(
        title: impl Into<SharedString>,
        initial: T,
        w: &mut Window,
        cx: &mut App,
        picker: impl Fn(T, Box<dyn Fn(T, &mut Window, &mut App)>) -> E + 'static,
    ) -> ui::Presentation<T> {
        Self::pick_if(title, initial, w, cx, |_| true, picker)
    }
    /// Keep the confirmation disabled while the draft is incomplete or invalid.
    pub fn pick_if<T: Clone + 'static, E: IntoElement>(
        title: impl Into<SharedString>,
        initial: T,
        w: &mut Window,
        cx: &mut App,
        valid: impl Fn(&T) -> bool + 'static,
        picker: impl Fn(T, Box<dyn Fn(T, &mut Window, &mut App)>) -> E + 'static,
    ) -> ui::Presentation<T> {
        let title = title.into();
        let valid = Rc::new(valid);
        Self::show(w, cx, move |answer, w, cx| {
            let valid = valid.clone();
            let strings = *MaterialStrings::current(w, cx);
            let draft = w.use_state(cx, |_, _| initial.clone());
            let enabled = valid(draft.read(cx));
            let edit = draft.clone();
            let content = picker(
                draft.read(cx).clone(),
                Box::new(move |value, _, cx| {
                    edit.update(cx, |draft, cx| {
                        *draft = value;
                        cx.notify();
                    });
                }),
            );
            let close = answer.clone();
            let cancel = answer.clone();
            Self::new("picker", title.clone(), move |w, _| {
                close.dismiss(w);
            })
            .child(center().w_full().child(content))
            .action(
                Button::new("cancel", strings.cancel)
                    .style(ButtonStyle::Text)
                    .on_click(move |_, w, _| {
                        cancel.dismiss(w);
                    }),
            )
            .action(
                Button::new("confirm", strings.confirm)
                    .disabled(!enabled)
                    .on_click(move |_, w, cx| {
                        if valid(draft.read(cx)) {
                            answer.finish(draft.read(cx).clone(), w);
                        }
                    }),
            )
        })
    }

    pub fn confirm(title: impl Into<SharedString>) -> Confirmation {
        Confirmation {
            title: title.into(),
            message: None,
            confirm: None,
            cancel: None,
        }
    }
    /// Present custom contents. The response can carry a typed value back.
    pub fn show<T: 'static>(
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> Dialog + 'static,
    ) -> ui::Presentation<T> {
        w.present_surface(cx, move |answer, w, cx| {
            let mut dialog = build(answer.clone(), w, cx);
            dialog.frame = Some(Theme::current(w, cx).motion.transient(&answer, w, cx));
            dialog
        })
    }
}
impl Confirmation {
    pub fn message(mut self, s: impl Into<SharedString>) -> Self {
        self.message = Some(s.into());
        self
    }
    pub fn confirm_label(mut self, s: impl Into<SharedString>) -> Self {
        self.confirm = Some(s.into());
        self
    }
    pub fn cancel_label(mut self, s: impl Into<SharedString>) -> Self {
        self.cancel = Some(s.into());
        self
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> ui::Presentation<bool> {
        let strings = *MaterialStrings::current(w, cx);
        let yes = self.confirm.unwrap_or_else(|| strings.confirm.into());
        let no = self.cancel.unwrap_or_else(|| strings.cancel.into());
        Dialog::show(w, cx, move |answer, _, _| {
            let dismiss = answer.clone();
            let cancel = answer.clone();
            let mut dialog = Dialog::new("confirm", self.title.clone(), move |w, _| {
                dismiss.dismiss(w);
            });
            if let Some(text) = &self.message {
                dialog = dialog.message(text.clone())
            }
            dialog
                .action(
                    Button::new("no", no.clone())
                        .style(ButtonStyle::Text)
                        .on_click(move |_, w, _| {
                            cancel.finish(false, w);
                        }),
                )
                .action(Button::new("yes", yes.clone()).on_click(move |_, w, _| {
                    answer.finish(true, w);
                }))
        })
    }
}
impl Snackbar {
    /// Enqueue an announcement. Resolves to `Some(true)` when its action runs,
    /// `Some(false)` on timeout or `None` if the queue is cleared.
    pub fn show(self, w: &mut Window, cx: &mut App) -> ui::Presentation<bool> {
        let delay = self
            .timeout
            .as_ref()
            .map_or(Duration::from_secs(4), |(d, _)| *d);
        w.enqueue_notice(cx, move |done, w, cx| {
            let timeout = done.clone();
            let mut bar = Self::new(self.id.clone(), self.text.clone());
            bar.frame = Some(Theme::current(w, cx).motion.transient(&done, w, cx));
            let on_timeout = self.timeout.as_ref().map(|(_, f)| f.clone());
            bar = bar.timeout(delay, move |w, cx| {
                if timeout.finish(false, w)
                    && let Some(f) = &on_timeout
                {
                    f(w, cx);
                }
            });
            if let Some((text, f)) = &self.action {
                let action = f.clone();
                bar = bar.action(text.clone(), move |e, w, cx| {
                    if done.finish(true, w) {
                        action(e, w, cx)
                    }
                })
            }
            let bounds = w.fully_visible_bounds();
            center()
                .absolute()
                .left(bounds.left())
                .w(bounds.size.width)
                .bottom(w.viewport_size().height - bounds.bottom() + px(12.))
                .child(bar)
        })
    }
}

#[derive(Clone, Default)]
pub struct LicensePage {
    entries: Vec<(SharedString, SharedString)>,
}
impl LicensePage {
    pub fn new() -> Self {
        Self::default()
    }
    /// Supply the actual notices shipped by your application.
    pub fn license(
        mut self,
        package: impl Into<SharedString>,
        text: impl Into<SharedString>,
    ) -> Self {
        self.entries.push((package.into(), text.into()));
        self
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> ui::Presentation<()> {
        let title = MaterialStrings::current(w, cx).licenses;
        Navigator::push(title, w, cx, move |answer, w, cx| {
            let t = Theme::current(w, cx);
            let back = MaterialStrings::current(w, cx).close;
            let header = AppBar::new("licenses", title).leading(
                IconButton::new("close", back, Icon::Back).on_click(move |_, w, _| {
                    answer.finish((), w);
                }),
            );
            let entries = self.entries.iter().enumerate().map(|(i, (name, license))| {
                column()
                    .id(i)
                    .flex_none()
                    .w_full()
                    .p(px(16.))
                    .gap(px(12.))
                    .child(
                        div()
                            .type_style(t.typography.title_large)
                            .child(name.clone()),
                    )
                    .child(
                        div()
                            .type_style(t.typography.body_medium)
                            .child(license.clone()),
                    )
            });
            Scaffold::new()
                .app_bar(header)
                .child(ScrollView::new("notices").children(entries))
        })
    }
}
pub struct AboutDialog {
    name: SharedString,
    version: SharedString,
    description: Option<SharedString>,
    licenses: Option<LicensePage>,
}
impl AboutDialog {
    pub fn new(name: impl Into<SharedString>, version: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            version: version.into(),
            description: None,
            licenses: None,
        }
    }
    pub fn description(mut self, text: impl Into<SharedString>) -> Self {
        self.description = Some(text.into());
        self
    }
    pub fn licenses(mut self, licenses: LicensePage) -> Self {
        self.licenses = Some(licenses);
        self
    }
    pub fn show(self, w: &mut Window, cx: &mut App) -> ui::Presentation<()> {
        Dialog::show(w, cx, move |answer, w, cx| {
            let strings = *MaterialStrings::current(w, cx);
            let cancel = answer.clone();
            let mut dialog = Dialog::new("about", self.name.clone(), move |w, _| {
                cancel.dismiss(w);
            })
            .message(self.version.clone());
            if let Some(message) = &self.description {
                dialog = dialog.child(message.clone())
            }
            if let Some(page) = self.licenses.clone() {
                dialog = dialog.action(
                    Button::new("licenses", strings.licenses)
                        .style(ButtonStyle::Text)
                        .on_click(move |_, w, cx| page.clone().show(w, cx).detach()),
                )
            }
            dialog.action(
                Button::new("close", strings.close)
                    .style(ButtonStyle::Text)
                    .on_click(move |_, w, _| {
                        answer.finish((), w);
                    }),
            )
        })
    }
}
