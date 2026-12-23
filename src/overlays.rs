use super::*;
use maui::{AnimationExt, Pixels, Point};
use std::time::Duration;

fn present(
    id: ElementId,
    title: SharedString,
    content: AnyElement,
    dismiss: Dismiss,
    placement: ui::ModalPlacement,
    outside: bool,
    t: Theme,
) -> ui::Modal {
    let surface =
        div()
            .child(content)
            .with_spring((id.clone(), "enter"), t.motion.enter(), |el, p| {
                el.opacity(p)
            });
    ui::Modal::new(id, title, surface, dismiss)
        .placement(placement)
        .scrim(t.colors.scrim)
        .dismiss_outside(outside)
}

/// Mount conditionally. Both Escape and system back request dismissal.
#[derive(maui::IntoElement)]
pub struct Dialog {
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
        let width = (size.width - px(32.)).clamp(px(1.), px(440.));
        let height = (size.height - px(32.)).max(px(1.));
        let panel = column()
            .w(width)
            .max_h(height)
            .bg(c.surface_container_high)
            .text_color(c.on_surface)
            .rounded(px(t.corners.extra_large))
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
        present(
            self.id,
            self.title,
            panel.into_any_element(),
            self.dismiss,
            ui::ModalPlacement::Center,
            self.outside,
            t,
        )
    }
}

#[derive(maui::IntoElement)]
pub struct BottomSheet {
    id: ElementId,
    label: SharedString,
    children: Vec<AnyElement>,
    dismiss: Dismiss,
}
parent!(BottomSheet);
impl BottomSheet {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        dismiss: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: Vec::new(),
            dismiss: Box::new(dismiss),
        }
    }
}
impl RenderOnce for BottomSheet {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let size = w.fully_visible_bounds().size;
        let panel = column()
            .w(size.width.min(px(640.)))
            .max_h(size.height * 0.88)
            .bg(c.surface_container)
            .text_color(c.on_surface)
            .rounded_t(px(t.corners.extra_large))
            .p(px(20.))
            .gap(px(12.))
            .child(center().child(div().w(px(32.)).h(px(4.)).rounded_full().bg(c.outline)))
            .child(
                column()
                    .id("sheet")
                    .min_h_0()
                    .overflow_y_scroll()
                    .gap(px(12.))
                    .children(self.children),
            );
        present(
            self.id,
            self.label,
            panel.into_any_element(),
            self.dismiss,
            ui::ModalPlacement::Bottom,
            true,
            t,
        )
    }
}

/// A modal popup anchored to a position in window coordinates.
#[derive(maui::IntoElement)]
pub struct Menu {
    id: ElementId,
    label: SharedString,
    position: Point<Pixels>,
    items: Vec<(SharedString, bool, Action)>,
    dismiss: WindowCallback,
}
impl Menu {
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
                                    close(w, cx);
                                    action(e, w, cx);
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
        ui::Modal::new(self.id, self.label, menu, move |w, cx| {
            (self.dismiss)(w, cx)
        })
        .role(Role::Menu)
        .placement(ui::ModalPlacement::At(self.position))
    }
}

struct Tip(SharedString);
impl Render for Tip {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(w, cx);
        div()
            .id("tooltip")
            .role(Role::Tooltip)
            .type_style(t.typography.body_small)
            .px(px(10.))
            .py(px(6.))
            .rounded(px(t.corners.small))
            .bg(t.colors.inverse_surface)
            .text_color(t.colors.inverse_on_surface)
            .child(self.0.clone())
    }
}

#[derive(maui::IntoElement)]
pub struct Tooltip {
    id: ElementId,
    label: SharedString,
    content: AnyElement,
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
        }
    }
}
impl RenderOnce for Tooltip {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .aria_description(self.label.clone())
            .child(self.content)
            .tooltip(move |_, cx| cx.new(|_| Tip(self.label.clone())).into())
    }
}

type SnackbarAction = (SharedString, Rc<dyn Fn(&ClickEvent, &mut Window, &mut App)>);

#[derive(maui::IntoElement)]
pub struct Snackbar {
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
        row()
            .id(self.id)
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
        w.present_surface(cx, build)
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
        w.present_surface(cx, move |answer, _, _| {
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
        w.enqueue_notice(cx, move |done, w, _| {
            let timeout = done.clone();
            let mut bar = Self::new(self.id.clone(), self.text.clone());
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
