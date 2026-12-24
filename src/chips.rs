use super::*;

struct Chip {
    id: ElementId,
    label: SharedString,
    leading: Option<AnyElement>,
    selected: Option<bool>,
    avatar: bool,
    elevated: bool,
    disabled: bool,
    click: Option<Action>,
    remove: Option<Action>,
}
impl Chip {
    fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            leading: None,
            selected: None,
            avatar: false,
            elevated: false,
            disabled: false,
            click: None,
            remove: None,
        }
    }
    fn render(self, w: &mut Window, cx: &mut App) -> Stateful<Div> {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let checked = self.selected == Some(true);
        let mixed = t
            .motion
            .state((self.id.clone(), "selected"), checked, w, cx);
        let base = if self.elevated {
            c.surface_container_low
        } else {
            maui::transparent_black()
        };
        let bg = mix_color(
            t.chips.background.unwrap_or(base),
            t.chips.selected.unwrap_or(c.secondary_container),
            mixed,
        );
        let ink = mix_color(c.on_surface_variant, c.on_secondary_container, mixed);
        let r = px(if self.avatar {
            18.
        } else {
            t.chips.radius.unwrap_or(t.corners.small)
        });
        let disabled = self.disabled;
        let mut body = row()
            .id(self.id)
            .min_h(px(32.))
            .rounded(r)
            .bg(bg)
            .type_style(t.typography.label_large)
            .text_color(ink)
            .when(!self.elevated, |e| {
                e.border_1()
                    .border_color(c.outline_variant.opacity(1. - mixed))
            })
            .when(self.elevated && !disabled && t.elevation, |e| e.shadow_sm())
            .when(disabled, |e| e.opacity(0.38));
        let slot = if self.leading.is_some() { 1. } else { mixed };
        let leading = if self.avatar || mixed == 0. {
            self.leading
        } else if let Some(icon) = self.leading {
            Some(
                icon_pair(
                    icon,
                    Icon::Check.draw(18., ink).into_any_element(),
                    18.,
                    mixed,
                )
                .into_any_element(),
            )
        } else {
            Some(
                Icon::Check
                    .draw(18. * mixed, ink.opacity(mixed))
                    .into_any_element(),
            )
        };
        let content = row()
            .min_h(px(30.))
            .gap(px(6. * slot))
            .pl(px(if self.avatar { 3. } else { 12. - 4. * slot }))
            .pr(px(if self.remove.is_some() { 0. } else { 12. }))
            .children(leading)
            .child(self.label.clone());
        if let Some(click) = self.click {
            let role = if self.selected.is_some() {
                Role::CheckBox
            } else {
                Role::Button
            };
            let action = ui::pressable("label", role, self.label.clone(), disabled, click)
                .when_some(self.selected, |e, v| {
                    e.aria_toggled(if v {
                        maui::Toggled::True
                    } else {
                        maui::Toggled::False
                    })
                });
            body = body.child(
                target(action, ink, maui::transparent_black(), false, t)
                    .rounded(r)
                    .child(content),
            );
        } else {
            body = body.child(content);
        }
        if let Some(remove) = self.remove {
            let label = format!("{} {}", MaterialStrings::current(w, cx).remove, self.label);
            let close = ui::pressable("remove", Role::Button, label, disabled, remove);
            body = body.child(
                target(close, ink, maui::transparent_black(), false, t)
                    .rounded_full()
                    .size(px(30.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(Icon::Close.draw(18., ink)),
            );
        }
        body
    }
}
macro_rules! chip {
    ($name:ident) => {
        #[derive(maui::IntoElement)]
        pub struct $name(Chip);
        impl $name {
            pub fn disabled(mut self, disabled: bool) -> Self {
                self.0.disabled = disabled;
                self
            }
            pub fn elevated(mut self) -> Self {
                self.0.elevated = true;
                self
            }
            pub fn leading(mut self, child: impl IntoElement) -> Self {
                self.0.leading = Some(ui::scope(IconSize(18.), child).into_any_element());
                self
            }
        }
        impl RenderOnce for $name {
            fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
                self.0.render(w, cx)
            }
        }
    };
}
macro_rules! action_chip {
    ($name:ident) => {
        chip!($name);
        impl $name {
            pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
                Self(Chip::new(id, label))
            }
            pub fn on_click(
                mut self,
                f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
            ) -> Self {
                self.0.click = Some(Box::new(f));
                self
            }
        }
    };
}
action_chip!(AssistChip);
action_chip!(SuggestionChip);
action_chip!(InputChip);
impl InputChip {
    pub fn avatar(mut self, avatar: impl IntoElement) -> Self {
        self.0.avatar = true;
        self.0.leading = Some(
            center()
                .rounded_full()
                .size(px(24.))
                .overflow_hidden()
                .child(avatar)
                .into_any_element(),
        );
        self
    }
    /// The remove action is its own keyboard and accessibility target.
    pub fn on_remove(
        mut self,
        remove: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.0.remove = Some(Box::new(remove));
        self
    }
}
chip!(FilterChip);
impl FilterChip {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        checked: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut chip = Chip::new(id, label);
        chip.selected = Some(checked);
        chip.click = Some(Box::new(move |_, w, cx| change(!checked, w, cx)));
        Self(chip)
    }
}
