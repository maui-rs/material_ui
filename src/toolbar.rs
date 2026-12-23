use super::*;
use maui::AnimationExt;

/// Floating action strip. Leading and trailing groups collapse independently
/// of the main actions, which remain reachable by keyboard.
#[derive(maui::IntoElement)]
pub struct FloatingToolbar {
    id: ElementId,
    label: SharedString,
    vertical: bool,
    expanded: bool,
    vibrant: bool,
    before: Vec<AnyElement>,
    children: Vec<AnyElement>,
    after: Vec<AnyElement>,
    fab: Option<AnyElement>,
}
parent!(FloatingToolbar);
impl FloatingToolbar {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            vertical: false,
            expanded: true,
            vibrant: false,
            before: vec![],
            children: vec![],
            after: vec![],
            fab: None,
        }
    }
    pub fn vertical(mut self) -> Self {
        self.vertical = true;
        self
    }
    pub fn vibrant(mut self) -> Self {
        self.vibrant = true;
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = expanded;
        self
    }
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.before.push(el.into_any_element());
        self
    }
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.after.push(el.into_any_element());
        self
    }
    pub fn floating_action_button(mut self, el: impl IntoElement) -> Self {
        self.fab = Some(el.into_any_element());
        self
    }
}
impl RenderOnce for FloatingToolbar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::current(w, cx);
        let c = theme.colors;
        let axis = || row().when(self.vertical, |el| el.flex_col());
        let reveal = |el: Div, p: f32| el.opacity(p.clamp(0., 1.));
        let list = axis()
            .id(self.id)
            .role(Role::Toolbar)
            .aria_label(self.label)
            .bg(if self.vibrant {
                c.primary_container
            } else {
                c.surface_container_high
            })
            .gap(px(4.))
            .p(px(8.))
            .rounded_full()
            .when(theme.elevation, |el| el.shadow_md())
            .when(self.expanded && !self.before.is_empty(), |el| {
                el.child(axis().gap(px(4.)).children(self.before).with_spring(
                    "leading",
                    theme.motion.enter(),
                    reveal,
                ))
            })
            .children(self.children)
            .when(self.expanded && !self.after.is_empty(), |el| {
                el.child(axis().gap(px(4.)).children(self.after).with_spring(
                    "trailing",
                    theme.motion.enter(),
                    reveal,
                ))
            });
        axis().gap(px(8.)).child(list).children(self.fab)
    }
}

struct MenuAction {
    label: SharedString,
    icon: Icon,
    click: Action,
}
/// A floating action button that expands into a modal, keyboard-accessible menu.
#[derive(maui::IntoElement)]
pub struct FabMenu {
    id: ElementId,
    label: SharedString,
    icon: Icon,
    items: Vec<MenuAction>,
}
impl FabMenu {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, icon: Icon) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon,
            items: vec![],
        }
    }
    pub fn item(
        mut self,
        label: impl Into<SharedString>,
        icon: Icon,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.items.push(MenuAction {
            label: label.into(),
            icon,
            click: Box::new(f),
        });
        self
    }
}
impl RenderOnce for FabMenu {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let items = Rc::new(self.items);
        let label = self.label;
        FloatingActionButton::new(self.id, label.clone(), self.icon)
            .expanded(false)
            .disabled(items.is_empty())
            .on_click(move |_, w, cx| {
                let items = items.clone();
                let label = label.clone();
                w.present_surface(cx, move |response: ui::Response<()>, w, cx| {
                    let t = Theme::current(w, cx);
                    let close = response.clone();
                    let dismiss = response.clone();
                    let mut menu = column()
                        .gap(px(8.))
                        .items_end()
                        .p(px(16.))
                        .max_h(w.fully_visible_bounds().size.height)
                        .max_w(w.fully_visible_bounds().size.width)
                        .id("fab-actions")
                        .overflow_y_scroll();
                    for (i, item) in items.iter().enumerate() {
                        let items = items.clone();
                        let done = response.clone();
                        let button = Button::new(("item", i), item.label.clone())
                            .icon(item.icon)
                            .size(ButtonSize::Medium)
                            .style(ButtonStyle::Tonal)
                            .on_click(move |e, w, cx| {
                                if done.finish((), w) {
                                    (items[i].click)(e, w, cx)
                                }
                            });
                        menu = menu.child(div().child(button).with_spring(
                            ("appear", i),
                            t.motion.enter(),
                            |el, p| el.opacity(p),
                        ));
                    }
                    let menu = menu.child(
                        FloatingActionButton::new(
                            "close",
                            MaterialStrings::current(w, cx).close,
                            Icon::Close,
                        )
                        .expanded(true)
                        .on_click(move |_, w, _| {
                            close.dismiss(w);
                        }),
                    );
                    ui::Modal::new("fab-menu", label.clone(), menu, move |w, _| {
                        dismiss.dismiss(w);
                    })
                    .role(Role::Menu)
                    .placement(ui::ModalPlacement::BottomEnd)
                    .scrim(t.colors.scrim)
                })
                .detach()
            })
    }
}
