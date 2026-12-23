use super::*;

#[derive(maui::IntoElement, Default)]
pub struct Surface {
    children: Vec<AnyElement>,
    color: Option<Hsla>,
    ink: Option<Hsla>,
    raised: bool,
}
parent!(Surface);
impl Surface {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn colors(mut self, bg: Hsla, fg: Hsla) -> Self {
        self.color = Some(bg);
        self.ink = Some(fg);
        self
    }
    pub fn raised(mut self, value: bool) -> Self {
        self.raised = value;
        self
    }
}
impl RenderOnce for Surface {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        column()
            .bg(self.color.unwrap_or(t.colors.surface))
            .text_color(self.ink.unwrap_or(t.colors.on_surface))
            .type_style(t.typography.body_large)
            .when(self.raised && t.elevation, |el| el.shadow_md())
            .children(self.children)
    }
}

#[derive(maui::IntoElement, Default)]
pub struct Card {
    children: Vec<AnyElement>,
    outlined: bool,
    raised: bool,
}
parent!(Card);
impl Card {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn outlined(mut self) -> Self {
        self.outlined = true;
        self
    }
    pub fn elevated(mut self) -> Self {
        self.raised = true;
        self
    }
}
impl RenderOnce for Card {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        column()
            .w_full()
            .gap(px(12.))
            .p(px(16.))
            .rounded(px(t.corners.large))
            .type_style(t.typography.body_large)
            .bg(if self.outlined {
                c.surface
            } else {
                c.surface_container
            })
            .text_color(c.on_surface)
            .when(self.outlined, |el| {
                el.border_1().border_color(c.outline_variant)
            })
            .when(self.raised && t.elevation, |el| el.shadow_md())
            .children(self.children)
    }
}

#[derive(maui::IntoElement, Default)]
pub struct Divider {
    vertical: bool,
}
impl Divider {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn vertical() -> Self {
        Self { vertical: true }
    }
}
impl RenderOnce for Divider {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = div()
            .flex_none()
            .bg(Theme::current(w, cx).colors.outline_variant);
        if self.vertical {
            line.h_full().w(px(1.))
        } else {
            line.w_full().h(px(1.))
        }
    }
}

#[derive(maui::IntoElement)]
pub struct Badge {
    label: SharedString,
    content: Option<AnyElement>,
}
impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            content: None,
        }
    }
    pub fn over(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
}
impl RenderOnce for Badge {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let badge = center()
            .rounded_full()
            .bg(c.error)
            .text_color(c.focus_on(c.error))
            .type_style(t.typography.body_small)
            .when(self.label.is_empty(), |el| el.size(px(8.)))
            .when(!self.label.is_empty(), |el| {
                el.min_w(px(18.))
                    .min_h(px(18.))
                    .px(px(5.))
                    .child(self.label)
            });
        match self.content {
            None => badge,
            Some(child) => div()
                .relative()
                .child(child)
                .child(badge.absolute().top(px(-4.)).right(px(-6.))),
        }
    }
}

#[derive(maui::IntoElement)]
pub struct Avatar {
    content: AnyElement,
    size: f32,
}
impl Avatar {
    pub fn new(content: impl IntoElement) -> Self {
        Self {
            content: content.into_any_element(),
            size: 40.,
        }
    }
    pub fn size(mut self, diameter: f32) -> Self {
        self.size = diameter;
        self
    }
}
impl RenderOnce for Avatar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(w, cx).colors;
        center()
            .size(px(self.size))
            .flex_none()
            .overflow_hidden()
            .rounded_full()
            .text_size(px(self.size * 0.42))
            .bg(c.primary_container)
            .text_color(c.on_primary_container)
            .child(self.content)
    }
}

#[derive(maui::IntoElement)]
pub struct ListTile {
    id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    action: Option<Action>,
    selected: bool,
    disabled: bool,
}
impl ListTile {
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            trailing: None,
            action: None,
            selected: false,
            disabled: false,
        }
    }
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }
    pub fn trailing(mut self, el: impl IntoElement) -> Self {
        self.trailing = Some(el.into_any_element());
        self
    }
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
    pub fn selected(mut self, value: bool) -> Self {
        self.selected = value;
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
}
impl RenderOnce for ListTile {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let (bg, fg) = if self.selected {
            (c.secondary_container, c.on_secondary_container)
        } else {
            (maui::transparent_black(), c.on_surface)
        };
        let tile = if let Some(action) = self.action {
            target(
                ui::pressable(
                    self.id,
                    Role::Button,
                    self.title.clone(),
                    self.disabled,
                    action,
                ),
                fg,
                bg,
                self.disabled,
                t,
            )
        } else {
            div()
                .id(self.id)
                .role(Role::ListItem)
                .aria_label(self.title.clone())
                .bg(bg)
                .text_color(fg)
                .aria_disabled(self.disabled)
                .when(self.disabled, |el| el.opacity(0.38))
        };
        tile.flex()
            .items_center()
            .min_h(px(56.))
            .w_full()
            .gap(px(16.))
            .px(px(16.))
            .py(px(8.))
            .aria_selected(self.selected)
            .when_some(self.subtitle.clone(), |el, text| el.aria_description(text))
            .children(self.leading)
            .child(
                column()
                    .min_w_0()
                    .flex_1()
                    .type_style(t.typography.body_large)
                    .child(self.title)
                    .when_some(self.subtitle, |el, s| {
                        el.child(
                            div()
                                .type_style(t.typography.label_large)
                                .text_color(c.on_surface_variant)
                                .child(s),
                        )
                    }),
            )
            .children(self.trailing)
    }
}

#[derive(Default, Clone, Copy, Debug, PartialEq, Eq)]
pub enum AppBarSize {
    #[default]
    Small,
    Medium,
    Large,
}
#[derive(maui::IntoElement)]
pub struct AppBar {
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    children: Vec<AnyElement>,
    size: AppBarSize,
    centered: bool,
    scroll: Option<maui::ScrollHandle>,
}
parent!(AppBar);
impl AppBar {
    pub fn new(s: impl Into<SharedString>) -> Self {
        Self {
            title: s.into(),
            subtitle: None,
            leading: None,
            children: Vec::new(),
            size: AppBarSize::Small,
            centered: false,
            scroll: None,
        }
    }
    pub fn leading(mut self, el: impl IntoElement) -> Self {
        self.leading = Some(el.into_any_element());
        self
    }
    pub fn subtitle(mut self, s: impl Into<SharedString>) -> Self {
        self.subtitle = Some(s.into());
        self
    }
    pub fn size(mut self, size: AppBarSize) -> Self {
        self.size = size;
        self
    }
    pub fn centered(mut self) -> Self {
        self.centered = true;
        self
    }
    /// Collapse with the scroll handle attached to the body viewport.
    pub fn track(mut self, handle: &maui::ScrollHandle) -> Self {
        self.scroll = Some(handle.clone());
        self
    }
}
impl RenderOnce for AppBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let offset = self
            .scroll
            .map_or(0., |s| (-f32::from(s.offset().y)).max(0.));
        let i = self.size as usize;
        let height = if self.subtitle.is_some() {
            [64., 136., 152.][i]
        } else {
            [64., 112., 120.][i]
        };
        let expand = if i == 0 {
            0.
        } else {
            (1. - offset / (height - 64.)).clamp(0., 1.)
        };
        let mut style = t.typography.title_large;
        let large = [
            style,
            t.typography.headline_medium,
            t.typography.display_small,
        ][i];
        style.size += (large.size - style.size) * expand;
        style.line_height += (large.line_height - style.line_height) * expand;
        let headings = column()
            .min_w_0()
            .when(self.centered, |el| el.items_center())
            .child(
                div()
                    .truncate()
                    .type_style(style)
                    .id("app-bar-title")
                    .role(Role::Heading)
                    .aria_level(1)
                    .aria_label(self.title.clone())
                    .child(self.title),
            )
            .when_some(self.subtitle, |el, text| {
                el.child(
                    div()
                        .truncate()
                        .text_color(c.on_surface_variant)
                        .type_style(
                            [
                                t.typography.label_medium,
                                t.typography.label_large,
                                t.typography.title_medium,
                            ][i],
                        )
                        .id("app-bar-subtitle")
                        .role(Role::Label)
                        .aria_label(text.clone())
                        .child(text),
                )
            });
        let mut heads = Some(headings);
        let main = row()
            .min_h(px(64.))
            .gap(px(8.))
            .w_full()
            .children(self.leading)
            .child(
                column()
                    .flex_1()
                    .min_w_0()
                    .when(expand <= 0.12, |el| el.children(heads.take())),
            )
            .children(self.children);
        column()
            .w_full()
            .flex_none()
            .px(px(16.))
            .min_h(px(64. + (height - 64.) * expand))
            .bg(if offset > 0. {
                c.surface_container
            } else {
                c.surface
            })
            .text_color(c.on_surface)
            .child(main)
            .when_some(heads, |el, head| el.child(head.pb(px(8.))))
    }
}

/// Application frame with automatic safe-area and keyboard insets.
#[derive(maui::IntoElement, Default)]
pub struct Scaffold {
    children: Vec<AnyElement>,
    top: Option<AnyElement>,
    bottom: Option<AnyElement>,
    side: Option<AnyElement>,
    adaptive: Option<NavigationBar>,
    fab: Option<AnyElement>,
    message: Option<AnyElement>,
    edge_to_edge: bool,
}
parent!(Scaffold);
impl Scaffold {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn app_bar(mut self, el: impl IntoElement) -> Self {
        self.top = Some(el.into_any_element());
        self
    }
    pub fn navigation(mut self, el: impl IntoElement) -> Self {
        self.bottom = Some(el.into_any_element());
        self
    }
    /// Use one destination model for a bar, rail or persistent drawer.
    /// Explicit bars and sidebars can coexist with adaptive navigation.
    pub fn adaptive_navigation(mut self, nav: NavigationBar) -> Self {
        self.adaptive = Some(nav);
        self
    }
    pub fn sidebar(mut self, el: impl IntoElement) -> Self {
        self.side = Some(el.into_any_element());
        self
    }
    pub fn floating_action_button(mut self, el: impl IntoElement) -> Self {
        self.fab = Some(el.into_any_element());
        self
    }
    pub fn snackbar(mut self, el: impl IntoElement) -> Self {
        self.message = Some(el.into_any_element());
        self
    }
    pub fn edge_to_edge(mut self, value: bool) -> Self {
        self.edge_to_edge = value;
        self
    }
}
impl RenderOnce for Scaffold {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        if w.supports(maui::WindowCapabilities::SYSTEM_BAR_APPEARANCE) {
            w.set_system_bar_appearance(t.colors.bar_appearance());
        }
        let layout = NavigationLayout::for_width(w.fully_visible_bounds().size.width);
        let (bottom, side) = match self.adaptive {
            None => (None, None),
            Some(nav) if layout == NavigationLayout::Bar => (Some(nav.adapt(layout)), None),
            Some(nav) => (None, Some(nav.adapt(layout))),
        };
        let body = column()
            .flex_1()
            .min_h_0()
            .min_w_0()
            .h_full()
            .relative()
            .children(self.children)
            .when(self.fab.is_some() || self.message.is_some(), |el| {
                // Stack by measured height so a wrapping message never covers the action.
                let floating = column()
                    .absolute()
                    .w_full()
                    .bottom(px(if self.message.is_some() { 8. } else { 16. }))
                    .gap(px(12.))
                    .when_some(self.fab, |el, fab| {
                        el.child(row().w_full().px(px(16.)).justify_end().child(fab))
                    })
                    .when_some(self.message, |el, message| {
                        el.child(center().w_full().px(px(8.)).child(message))
                    });
                el.child(floating)
            });
        column()
            .size_full()
            .bg(t.colors.surface)
            .text_color(t.colors.on_surface)
            .type_style(t.typography.body_large)
            .when(!self.edge_to_edge, |el| {
                let padding = w.safe_area_padding();
                el.pt(padding.top)
                    .pb(padding.bottom)
                    .pl(padding.left)
                    .pr(padding.right)
            })
            .children(self.top)
            .child(
                row()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .children(side)
                    .children(self.side)
                    .child(body),
            )
            .children(self.bottom)
            .children(bottom)
    }
}

/// A bottom toolbar with an optional trailing floating action.
#[derive(Default, maui::IntoElement)]
pub struct BottomAppBar {
    children: Vec<AnyElement>,
    fab: Option<AnyElement>,
    label: Option<SharedString>,
}
parent!(BottomAppBar);
impl BottomAppBar {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn floating_action_button(mut self, button: impl IntoElement) -> Self {
        self.fab = Some(button.into_any_element());
        self
    }
}
impl RenderOnce for BottomAppBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(w, cx).colors;
        row()
            .id("bottom-app-bar")
            .role(Role::Toolbar)
            .when_some(self.label, |el, s| el.aria_label(s))
            .min_h(px(80.))
            .w_full()
            .gap(px(8.))
            .px(px(12.))
            .py(px(8.))
            .bg(c.surface_container)
            .text_color(c.on_surface_variant)
            .child(row().flex_1().min_w_0().flex_wrap().children(self.children))
            .children(self.fab)
    }
}
