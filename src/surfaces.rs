use super::*;
use maui::BoxShadow;

/// Material elevation levels. Surface tint and shadows can also be applied
/// independently to custom elements.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Elevation {
    #[default]
    Level0,
    Level1,
    Level2,
    Level3,
    Level4,
    Level5,
}

impl Elevation {
    pub const ALL: [Self; 6] = [
        Self::Level0,
        Self::Level1,
        Self::Level2,
        Self::Level3,
        Self::Level4,
        Self::Level5,
    ];

    pub fn dp(self) -> u8 {
        [0, 1, 3, 6, 8, 12][self as usize]
    }

    pub fn tint_opacity(self) -> f32 {
        [0., 0.05, 0.08, 0.11, 0.12, 0.14][self as usize]
    }

    pub fn tinted_surface(self, colors: &ColorScheme) -> Hsla {
        colors
            .surface
            .blend(colors.surface_tint.opacity(self.tint_opacity()))
    }

    pub fn shadows(self, color: Hsla) -> Vec<BoxShadow> {
        if self == Self::Level0 {
            return Vec::new();
        }
        let dp = f32::from(self.dp());
        vec![
            BoxShadow::new(px(0.), px(1.), color.opacity(0.24)).blur_radius(px(2.)),
            BoxShadow::new(px(0.), px(dp * 0.5), color.opacity(0.16))
                .blur_radius(px(dp * 1.5 + 1.)),
        ]
    }
}

#[derive(maui::IntoElement, Default)]
pub struct Surface {
    pub(crate) children: Vec<AnyElement>,
    color: Option<Hsla>,
    ink: Option<Hsla>,
    elevation: Elevation,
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
    /// Use the level's surface tint unless overridden by `colors`.
    pub fn elevation(mut self, level: Elevation) -> Self {
        self.elevation = level;
        self
    }
}
impl RenderOnce for Surface {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        self.build(Theme::current(w, cx))
    }
}
impl Surface {
    pub(crate) fn build(self, t: Theme) -> Div {
        column()
            .bg(self
                .color
                .unwrap_or_else(|| self.elevation.tinted_surface(&t.colors)))
            .text_color(self.ink.unwrap_or(t.colors.on_surface))
            .type_style(t.typography.body_large)
            .when(t.elevation && self.elevation != Elevation::Level0, |el| {
                el.shadow(self.elevation.shadows(t.colors.shadow))
            })
            .children(self.children)
    }
}

#[derive(maui::IntoElement, Default)]
pub struct Card {
    children: Vec<AnyElement>,
    outlined: bool,
    raised: bool,
    response: Option<InkResponse>,
}
parent!(Card);
impl Card {
    /// Use one activation target for the entire card.
    pub fn interactive(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
    ) -> InteractiveCard {
        InteractiveCard {
            card: Self::new(),
            response: InkResponse::new(id, label),
        }
    }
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
#[derive(maui::IntoElement)]
pub struct InteractiveCard {
    card: Card,
    response: InkResponse,
}
impl ParentElement for InteractiveCard {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.card.extend(children)
    }
}
impl InteractiveCard {
    pub fn elevated(mut self) -> Self {
        self.card = self.card.elevated();
        self
    }
    pub fn outlined(mut self) -> Self {
        self.card = self.card.outlined();
        self
    }
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.response = self.response.on_click(action);
        self
    }
    pub fn on_long_press(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.response = self.response.on_long_press(action);
        self
    }
    pub fn selected(mut self, value: bool) -> Self {
        self.response = self.response.selected(value);
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.response = self.response.disabled(value);
        self
    }
}
impl RenderOnce for InteractiveCard {
    fn render(mut self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.card.response = Some(self.response);
        self.card
    }
}
impl RenderOnce for Card {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let bg = t.cards.background.unwrap_or(if self.outlined {
            c.surface
        } else if self.raised {
            c.surface_container_low
        } else {
            c.surface_container_highest
        });
        let fg = t.cards.foreground.unwrap_or(c.on_surface);
        let radius = t.cards.radius.unwrap_or(t.corners.large);
        let body = column()
            .gap(px(12.))
            .p(px(16.))
            .w_full()
            .type_style(t.typography.body_large)
            .children(self.children);
        let card = div()
            .w_full()
            .rounded(px(radius))
            .when(self.outlined, |el| {
                el.border_1().border_color(c.outline_variant)
            })
            .when(self.raised && t.elevation, |el| {
                el.shadow(Elevation::Level1.shadows(c.shadow))
            });
        if let Some(response) = self.response {
            card.child(
                response
                    .radius(radius)
                    .child(body)
                    .build(w, cx, (bg, fg))
                    .w_full(),
            )
        } else {
            card.bg(bg).text_color(fg).child(body)
        }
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
        let dot = self.label.is_empty();
        let badge = center()
            .rounded_full()
            .bg(c.error)
            .text_color(c.on_error)
            .type_style(t.typography.label_small)
            .when(dot, |el| el.size(px(8.)))
            .when(!dot, |el| {
                el.min_w(px(16.))
                    .min_h(px(16.))
                    .px(px(4.))
                    .whitespace_nowrap()
                    .child(self.label)
            });
        match self.content {
            None => badge,
            Some(child) => div().relative().child(child).child(
                badge
                    .absolute()
                    .top(px(if dot { 0. } else { -6. }))
                    .when_else(
                        w.system_preferences().right_to_left,
                        |el| el.right(relative(if dot { 0.8 } else { 0.6 })),
                        |el| el.left(relative(if dot { 0.8 } else { 0.6 })),
                    ),
            ),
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
        let active = t
            .motion
            .state((self.id.clone(), "tile-selection"), self.selected, w, cx);
        let bg = t
            .list_tiles
            .selected
            .unwrap_or(c.secondary_container)
            .opacity(active);
        let fg = mix_color(
            t.list_tiles.foreground.unwrap_or(c.on_surface),
            c.on_secondary_container,
            active,
        );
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
            .min_h(px(t.list_tiles.min_height.unwrap_or(56.)))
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
    pub(crate) id: ElementId,
    title: SharedString,
    subtitle: Option<SharedString>,
    leading: Option<AnyElement>,
    children: Vec<AnyElement>,
    size: AppBarSize,
    centered: bool,
    scroll: Option<maui::ScrollHandle>,
    collapse: Option<f32>,
}
parent!(AppBar);
impl AppBar {
    /// The ID scopes the heading, subtitle and actions independently of the displayed title.
    pub fn new(id: impl Into<ElementId>, title: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            subtitle: None,
            leading: None,
            children: Vec::new(),
            size: AppBarSize::Small,
            centered: false,
            scroll: None,
            collapse: None,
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
    pub(crate) fn expanded_height(&self) -> f32 {
        let i = self.size as usize;
        if self.subtitle.is_some() {
            [64., 136., 152.][i]
        } else {
            [64., 112., 120.][i]
        }
    }
    pub(crate) fn collapse(mut self, amount: f32) -> Self {
        self.collapse = Some(amount);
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
        let height = self.expanded_height();
        let offset = self.collapse.unwrap_or_else(|| {
            self.scroll
                .map_or(0., |s| (-f32::from(s.offset().y)).max(0.))
        });
        let i = self.size as usize;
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
        let raised = t
            .motion
            .state((self.id.clone(), "raised"), offset > 0., w, cx);
        let bar = column()
            .id(self.id)
            .relative()
            .w_full()
            .flex_none()
            .px(px(16.))
            .min_h(px(64. + (height - 64.) * expand))
            .bg(mix_color(c.surface, c.surface_container, raised))
            .text_color(c.on_surface);
        let title_index = usize::from(self.leading.is_some());
        let main = row()
            .min_h(px(64.))
            .gap(px(8.))
            .w_full()
            .children(self.leading);
        let slot = column().flex_1().min_w_0();
        if i == 0 {
            return bar.child(main.child(slot.child(headings)).children(self.children));
        }

        // Measure the space between the actual leading and trailing actions.
        // The same heading follows the scroll offset throughout the collapse.
        let slot_bounds = Rc::new(std::cell::Cell::new(None));
        let measured = slot_bounds.clone();
        let main = main
            .child(slot)
            .children(self.children)
            .on_children_prepainted(move |bounds, _, _| {
                measured.set(bounds.get(title_index).copied());
            });
        let title = maui::canvas(
            move |bounds, w, cx| {
                let slot = slot_bounds.get().unwrap_or(bounds);
                // Expand horizontally only after the title clears the actions.
                let spread = ((expand - 0.75) * 4.).clamp(0., 1.);
                let left = slot.left() + (bounds.left() - slot.left()) * spread;
                let width = slot.size.width + (bounds.size.width - slot.size.width) * spread;
                let mut title = headings.w(width).into_any_element();
                let size = title.layout_as_root(
                    maui::size(
                        maui::AvailableSpace::Definite(width),
                        maui::AvailableSpace::MaxContent,
                    ),
                    w,
                    cx,
                );
                let collapsed = slot.center().y - size.height / 2.;
                let expanded = bounds.top() + px(height - 8.) - size.height;
                let top = collapsed + (expanded - collapsed) * expand;
                title.prepaint_at(maui::point(left, top), w, cx);
                title
            },
            |_, mut title, w, cx| title.paint(w, cx),
        )
        .absolute()
        .top_0()
        .left(px(16.))
        .right(px(16.))
        .h_full();
        bar.child(main).child(title)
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
    id: Option<ElementId>,
    motion: Option<MotionScheme>,
    children: Vec<AnyElement>,
    fab: Option<AnyElement>,
    label: Option<SharedString>,
}
parent!(BottomAppBar);
impl BottomAppBar {
    pub fn new() -> Self {
        Self::default()
    }
    /// Assign a stable identity when more than one bar shares the same parent.
    pub fn id(mut self, id: impl Into<ElementId>) -> Self {
        self.id = Some(id.into());
        self
    }
    /// Override motion for the bar, its actions and the floating button.
    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.motion = Some(motion);
        self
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
        let t = Theme::current(w, cx);
        let c = t.colors;
        let motion = t.motion.resolve(self.motion);
        let id = self.id.unwrap_or_else(|| "bottom-app-bar".into());
        let progress =
            ui::spring_value_from((id.clone(), "bar-enter"), 0., 1., motion.entry(), w, cx)
                .clamp(0., 1.);
        let distance = motion.surface.travel(0.35);
        let bar = row()
            .id(id)
            .opacity(progress)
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
            .children(self.fab);
        motion.scope(ui::translate(bar, move |bounds| {
            maui::point(px(0.), bounds.size.height * (distance * (1. - progress)))
        }))
    }
}
