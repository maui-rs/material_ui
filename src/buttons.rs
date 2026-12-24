use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonStyle {
    #[default]
    Filled,
    Outlined,
    Tonal,
    Elevated,
    Text,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonSize {
    ExtraSmall,
    #[default]
    Small,
    Medium,
    Large,
    ExtraLarge,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ButtonShape {
    #[default]
    Round,
    Square,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum IconWidth {
    Narrow,
    #[default]
    Standard,
    Wide,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FabSize {
    Small,
    #[default]
    Regular,
    Medium,
    Large,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum FabColor {
    #[default]
    PrimaryContainer,
    SecondaryContainer,
    TertiaryContainer,
    Primary,
    Secondary,
    Tertiary,
    Surface,
}

impl ButtonSize {
    pub fn height(self) -> f32 {
        [32., 40., 56., 96., 136.][self as usize]
    }
    pub fn icon_size(self) -> f32 {
        [20., 20., 24., 32., 40.][self as usize]
    }
    fn square(self, c: Corners) -> f32 {
        match self {
            Self::ExtraSmall | Self::Small => c.medium,
            Self::Medium => c.large,
            _ => c.extra_large,
        }
    }
    fn pressed_radius(self, c: Corners) -> f32 {
        match self {
            Self::ExtraSmall | Self::Small => c.small,
            Self::Medium => c.medium,
            _ => c.large,
        }
    }
    fn text(self, t: &Theme) -> TypeStyle {
        match self {
            Self::ExtraSmall | Self::Small => t.typography.label_large,
            Self::Medium => t.typography.title_medium,
            Self::Large => t.typography.headline_small,
            Self::ExtraLarge => t.typography.headline_large,
        }
    }
}

#[derive(Default)]
struct GroupEdge {
    first: bool,
    last: bool,
    connected: bool,
    split: bool,
    redistribution: f32,
}

type ColorResolver = Box<dyn FnOnce(ButtonState) -> (Hsla, Hsla)>;

#[derive(maui::IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    icon: Option<AnyElement>,
    selected_icon: Option<AnyElement>,
    motion: Option<MotionScheme>,
    style: Option<ButtonStyle>,
    size: Option<ButtonSize>,
    shape: Option<ButtonShape>,
    width: Option<IconWidth>,
    selected: Option<bool>,
    expanded: Option<bool>,
    edge: Option<GroupEdge>,
    fab_size: Option<FabSize>,
    fab_color: Option<FabColor>,
    resolve: Option<ColorResolver>,
    content: Option<AnyElement>,
    colors: Option<(Hsla, Hsla)>,
    disabled: bool,
    focus: Option<maui::FocusHandle>,
    long_press: Option<Dismiss>,
    geometry: Option<WidgetStateProperty<ButtonGeometry>>,
    action: Option<Action>,
    icon_only: bool,
    fab: bool,
}
pub use maui::ui::WidgetState;
pub type ButtonState = WidgetState;
#[derive(Clone, Copy, Debug, Default)]
pub struct ButtonGeometry {
    pub radius: Option<f32>,
    pub padding: Option<f32>,
    pub border: Option<(f32, Hsla)>,
    pub elevated: Option<bool>,
}
impl Button {
    pub fn track_focus(mut self, focus: &maui::FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
    pub fn on_long_press(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.long_press = Some(Box::new(action));
        self
    }
    pub fn state_geometry(mut self, property: WidgetStateProperty<ButtonGeometry>) -> Self {
        self.geometry = Some(property);
        self
    }
    /// Apply a reusable state property to this button.
    pub fn state_colors(self, property: WidgetStateProperty<(Hsla, Hsla)>) -> Self {
        self.resolve_colors(move |state| property.resolve(state))
    }
    /// Resolve the container and content colors from live interaction state.
    pub fn resolve_colors(
        mut self,
        resolve: impl FnOnce(ButtonState) -> (Hsla, Hsla) + 'static,
    ) -> Self {
        self.resolve = Some(Box::new(resolve));
        self
    }
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            selected_icon: None,
            motion: None,
            style: None,
            size: None,
            shape: None,
            width: None,
            selected: None,
            expanded: None,
            edge: None,
            fab_size: None,
            fab_color: None,
            resolve: None,
            content: None,
            colors: None,
            disabled: false,
            action: None,
            focus: None,
            long_press: None,
            geometry: None,
            icon_only: false,
            fab: false,
        }
    }
    /// Override press and toggle motion for this button.
    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.motion = Some(motion);
        self
    }
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.style = Some(style);
        self
    }
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = Some(size);
        self
    }
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.shape = Some(shape);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }
    pub fn colors(mut self, bg: impl Into<Hsla>, fg: impl Into<Hsla>) -> Self {
        self.colors = Some((bg.into(), fg.into()));
        self
    }
    /// Custom content replaces the visual label. The accessible name stays intact.
    pub fn content(mut self, child: impl IntoElement) -> Self {
        self.content = Some(child.into_any_element());
        self
    }
    pub fn icon(mut self, icon: impl IntoElement) -> Self {
        self.icon = Some(icon.into_any_element());
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
}
impl RenderOnce for Button {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut t = Theme::current(w, cx);
        t.motion = t.motion.resolve(self.motion);
        let c = t.colors;
        let defaults = t.buttons;
        let size = self.size.or(defaults.size).unwrap_or_default();
        let style = self.style.or(defaults.style).unwrap_or_default();
        let shape = self.shape.or(defaults.shape).unwrap_or_default();
        let fab_size = self.fab_size.or(defaults.fab_size).unwrap_or_default();
        let selected = self.selected == Some(true);
        let active = if self.selected.is_some() {
            t.motion
                .sample(
                    (self.id.clone(), "toggle"),
                    u8::from(selected) as f32,
                    t.motion.slow_effects,
                    w,
                    cx,
                )
                .clamp(0., 1.)
        } else {
            0.
        };
        let palette = |selected| {
            if self.fab {
                match self.fab_color.or(defaults.fab_color).unwrap_or_default() {
                    FabColor::PrimaryContainer => (c.primary_container, c.on_primary_container),
                    FabColor::SecondaryContainer => {
                        (c.secondary_container, c.on_secondary_container)
                    }
                    FabColor::TertiaryContainer => (c.tertiary_container, c.on_tertiary_container),
                    FabColor::Primary => (c.primary, c.on_primary),
                    FabColor::Secondary => (c.secondary, c.on_secondary),
                    FabColor::Tertiary => (c.tertiary, c.on_tertiary),
                    FabColor::Surface => (c.surface_container_high, c.primary),
                }
            } else if selected {
                match style {
                    ButtonStyle::Outlined | ButtonStyle::Text => {
                        (c.inverse_surface, c.inverse_on_surface)
                    }
                    ButtonStyle::Tonal => (c.secondary, c.on_secondary),
                    _ => defaults.fill.unwrap_or((c.primary, c.on_primary)),
                }
            } else if self.selected.is_some()
                && matches!(style, ButtonStyle::Filled | ButtonStyle::Elevated)
            {
                (c.surface_container_high, c.on_surface_variant)
            } else {
                match style {
                    ButtonStyle::Filled => defaults.fill.unwrap_or((c.primary, c.on_primary)),
                    ButtonStyle::Tonal => (c.secondary_container, c.on_secondary_container),
                    ButtonStyle::Elevated => (c.surface_container_low, c.primary),
                    ButtonStyle::Outlined => (maui::transparent_black(), c.on_surface_variant),
                    ButtonStyle::Text => (maui::transparent_black(), c.primary),
                }
            }
        };
        let (bg, fg) = self.colors.unwrap_or_else(|| {
            if active <= 0. || active >= 1. {
                return palette(active >= 1.);
            }
            let (bg, fg) = palette(false);
            let (to_bg, to_fg) = palette(true);
            (mix_color(bg, to_bg, active), mix_color(fg, to_fg, active))
        });
        let disabled = self.disabled || (self.action.is_none() && self.long_press.is_none());
        let input = w.control_state(self.id.clone());
        let inherit = self.resolve.is_none() && self.colors.is_none();
        let (bg, fg) = self.resolve.map_or((bg, fg), |resolve| {
            resolve(ButtonState {
                error: false,
                input,
                selected,
                disabled,
            })
        });
        let fg = t.foreground_on(fg, bg);
        let geometry = self
            .geometry
            .map(|g| {
                g.resolve(ButtonState {
                    error: false,
                    input,
                    selected,
                    disabled,
                })
            })
            .unwrap_or_default();
        let action = self.action;
        let long = self
            .long_press
            .map(Rc::<dyn Fn(&mut Window, &mut App)>::from);
        let alternate = long.clone();
        let el = ui::pressable(
            self.id.clone(),
            Role::Button,
            self.label.clone(),
            disabled,
            move |ev, w, cx| {
                if let Some(action) = &action {
                    action(ev, w, cx)
                } else if let Some(f) = &alternate {
                    f(w, cx)
                }
            },
        );
        let h = if self.fab {
            [40., 56., 80., 96.][fab_size as usize]
        } else {
            size.height()
        };
        let pressed = !disabled && input.pressed;
        let p = t.motion.sample(
            (self.id.clone(), "press"),
            u8::from(pressed) as f32,
            t.motion.fast_spatial,
            w,
            cx,
        );
        let round = if shape == ButtonShape::Round {
            1. - active
        } else {
            active
        };
        let normal = if self.fab {
            [
                t.corners.medium,
                t.corners.large,
                t.corners.large_increased,
                t.corners.extra_large,
            ][fab_size as usize]
        } else {
            let square = size.square(t.corners);
            square + (h * 0.5 - square) * round
        };
        let mut radii = [normal; 2];
        let mut grow = 0.;
        let mut split = false;
        if let Some(edge) = self.edge {
            split = edge.split;
            if edge.connected && active < 1. {
                let inner = if split {
                    t.corners.extra_small
                } else {
                    t.corners.small
                };
                let inner = inner + (normal - inner) * active;
                if !edge.first {
                    radii[0] = inner;
                }
                if !edge.last {
                    radii[1] = inner;
                }
            }
            grow = edge.redistribution;
        }
        if w.system_preferences().right_to_left {
            radii.reverse();
        }
        let [l, r] = radii
            .map(|normal| px((normal + (size.pressed_radius(t.corners) - normal) * p).max(0.)));
        let width = match self.width.or(defaults.icon_width).unwrap_or_default() {
            IconWidth::Standard => h,
            IconWidth::Narrow => [28., 32., 48., 64., 88.][size as usize],
            IconWidth::Wide => [40., 52., 72., 128., 184.][size as usize],
        };
        let i = size as usize;
        let padding = if self.fab {
            [12., 16., 24., 32.][fab_size as usize]
        } else if split {
            [12., 16., 20., 36., 48.][i]
        } else if style == ButtonStyle::Text {
            [12., 12., 16., 32., 48.][i]
        } else {
            [16., 16., 24., 48., 64.][i]
        };
        let typography = if self.fab {
            match fab_size {
                FabSize::Medium => t.typography.title_large,
                FabSize::Large => t.typography.headline_small,
                _ => t.typography.label_large,
            }
        } else {
            size.text(&t)
        };
        let el = target(el, fg, bg, disabled, t)
            .control_style(inherit)
            .when(!disabled, |el| {
                el.when_some(self.focus, |el, h| el.track_focus(&h))
                    .when_some(long, |el, f| {
                        el.relative()
                            .child(ui::long_press_region(move |w, cx| f(w, cx)))
                    })
            })
            .when_some(self.selected, |el, b| {
                el.aria_toggled(if b {
                    maui::Toggled::True
                } else {
                    maui::Toggled::False
                })
            })
            .when_some(self.expanded, |el, b| el.aria_expanded(b))
            .flex()
            .items_center()
            .justify_center()
            .min_h(px(h.max(t.minimum_target())))
            .min_w(px((if self.icon_only && !self.fab {
                width + grow
            } else {
                h
            })
            .max(t.minimum_target())))
            .flex_none()
            .gap(px([8., 8., 8., 12., 16.][i]))
            .type_style(typography)
            .rounded_tl(l)
            .rounded_bl(l)
            .rounded_tr(r)
            .rounded_br(r)
            .when(!self.icon_only, |el| {
                el.px(px(geometry.padding.unwrap_or(padding).max(0.) + grow * 0.5))
            })
            .when(style == ButtonStyle::Outlined && active < 1., |el| {
                el.border(px([1., 1., 1., 2., 3.][i]))
                    .border_color(c.outline_variant.opacity(1. - active))
            })
            .when(
                t.elevation
                    && !disabled
                    && geometry
                        .elevated
                        .unwrap_or(self.fab || style == ButtonStyle::Elevated),
                |el| el.shadow_sm(),
            )
            .when_some(geometry.radius, |el, r| el.rounded(px(r.max(0.))))
            .when_some(geometry.border, |el, (width, color)| {
                el.border(px(width.max(0.))).border_color(color)
            })
            .when_some(self.icon, |el, icon| {
                let diameter = if self.fab {
                    [24., 24., 28., 36.][fab_size as usize]
                } else if self.icon_only {
                    [20., 24., 24., 32., 40.][i]
                } else {
                    size.icon_size()
                };
                let pulse = if t.motion.selection == SelectionTransition::Fade {
                    0.
                } else {
                    0.55 * active * (1. - active) + 0.12 * p
                };
                let size = IconSize(diameter * (1. - pulse));
                if let Some(other) = self.selected_icon {
                    el.child(ui::scope(size, icon_pair(icon, other, diameter, active)))
                } else if pulse != 0. {
                    el.child(center().size(px(diameter)).child(ui::scope(size, icon)))
                } else {
                    el.child(ui::scope(size, icon))
                }
            })
            .when(!self.icon_only, |el| {
                el.child(
                    self.content
                        .unwrap_or_else(|| self.label.into_any_element()),
                )
            });
        if disabled {
            el
        } else {
            ink::ink(el, self.id, fg, true, t, w, cx)
        }
    }
}

#[derive(maui::IntoElement)]
pub struct IconButton(Button);
impl IconButton {
    /// Cross-fade to this glyph when selected, preserving the hit target.
    pub fn selected_icon(mut self, icon: impl IntoElement) -> Self {
        self.0.selected_icon = Some(icon.into_any_element());
        self
    }
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.0.size = Some(size);
        self
    }
    pub fn width(mut self, width: IconWidth) -> Self {
        self.0.width = Some(width);
        self
    }
    pub fn shape(mut self, shape: ButtonShape) -> Self {
        self.0.shape = Some(shape);
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.0.selected = Some(selected);
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.0.expanded = Some(expanded);
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl IntoElement,
    ) -> Self {
        let mut b = Button::new(id, label).style(ButtonStyle::Text).icon(icon);
        b.icon_only = true;
        Self(b)
    }
    pub fn style(mut self, style: ButtonStyle) -> Self {
        self.0 = self.0.style(style);
        self
    }
}
#[derive(maui::IntoElement)]
pub struct FloatingActionButton(Button);
impl FloatingActionButton {
    pub fn size(mut self, size: FabSize) -> Self {
        self.0.fab_size = Some(size);
        self
    }
    pub fn color(mut self, color: FabColor) -> Self {
        self.0.fab_color = Some(color);
        self
    }
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.0.expanded = Some(expanded);
        self
    }
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        icon: impl IntoElement,
    ) -> Self {
        let mut b = Button::new(id, label).icon(icon);
        b.icon_only = true;
        b.fab = true;
        Self(b)
    }
    pub fn extended(mut self) -> Self {
        self.0.icon_only = false;
        self
    }
}
macro_rules! delegate_button {
    ($name:ident) => {
        impl $name {
            pub fn track_focus(mut self, focus: &maui::FocusHandle) -> Self {
                self.0 = self.0.track_focus(focus);
                self
            }
            pub fn on_long_press(mut self, f: impl Fn(&mut Window, &mut App) + 'static) -> Self {
                self.0 = self.0.on_long_press(f);
                self
            }
            pub fn state_geometry(mut self, p: WidgetStateProperty<ButtonGeometry>) -> Self {
                self.0 = self.0.state_geometry(p);
                self
            }
            pub fn motion(mut self, motion: MotionScheme) -> Self {
                self.0 = self.0.motion(motion);
                self
            }
            pub fn disabled(mut self, value: bool) -> Self {
                self.0 = self.0.disabled(value);
                self
            }
            pub fn on_click(
                mut self,
                f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0 = self.0.on_click(f);
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
                self.0
            }
        }
    };
}
delegate_button!(IconButton);
delegate_button!(FloatingActionButton);

/// A group of independent actions or connected, selectable buttons.
#[derive(maui::IntoElement)]
pub struct ButtonGroup {
    id: ElementId,
    buttons: Vec<Button>,
    connected: bool,
    split: bool,
    label: Option<SharedString>,
    size: Option<ButtonSize>,
}
impl ButtonGroup {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            buttons: vec![],
            connected: false,
            split: false,
            label: None,
            size: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn connected(mut self) -> Self {
        self.connected = true;
        self
    }
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = Some(size);
        self
    }
    pub fn button(mut self, button: Button) -> Self {
        self.buttons.push(button);
        self
    }
    pub fn icon_button(self, button: IconButton) -> Self {
        self.button(button.0)
    }
}
impl RenderOnce for ButtonGroup {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.buttons.len();
        let mut offsets = vec![0.; count];
        if !self.split && count > 1 {
            let motion = Theme::current(w, cx).motion;
            // Transfer width from the two immediate neighbours, keeping total
            // width constant even when a second press interrupts the first.
            w.with_id(self.id.clone(), |w| {
                for (i, b) in self.buttons.iter().enumerate() {
                    let active =
                        !b.disabled && b.action.is_some() && w.control_state(b.id.clone()).pressed;
                    let shift = motion.sample(
                        ("spread", i),
                        if active { 6. } else { 0. },
                        motion.fast_spatial,
                        w,
                        cx,
                    );
                    offsets[i] += shift;
                    let share = if i == 0 || i + 1 == count {
                        shift
                    } else {
                        shift / 2.
                    };
                    if i > 0 {
                        offsets[i - 1] -= share;
                    }
                    if i + 1 < count {
                        offsets[i + 1] -= share;
                    }
                }
            })
        }
        row()
            .id(self.id)
            .role(Role::Group)
            .when_some(self.label, |el, s| el.aria_label(s))
            .gap(px(if self.connected { 2. } else { 8. }))
            .children(self.buttons.into_iter().enumerate().map(|(i, mut b)| {
                b.size = b.size.or(self.size);
                b.edge = Some(GroupEdge {
                    first: i == 0,
                    last: i + 1 == count,
                    connected: self.connected,
                    split: self.split,
                    redistribution: offsets[i],
                });
                b
            }))
    }
}

/// Two independent activation targets. The trailing action usually opens a menu.
#[derive(maui::IntoElement)]
pub struct SplitButton(ButtonGroup);
impl SplitButton {
    pub fn new(id: impl Into<ElementId>, leading: Button, mut trailing: IconButton) -> Self {
        trailing.0.style = leading.style;
        trailing.0.colors = leading.colors;
        trailing.0.size = leading.size;
        let mut group = ButtonGroup::new(id)
            .connected()
            .button(leading)
            .icon_button(trailing);
        group.split = true;
        Self(group)
    }
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.0.size = Some(size);
        self
    }
}
impl RenderOnce for SplitButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
