use super::*;
use maui::{FocusHandle, MouseButton, TextInputAction, TextInputConfiguration};

#[derive(Clone, Copy, Default, PartialEq)]
pub enum FieldStyle {
    #[default]
    Outlined,
    Filled,
    Search,
}

/// Adjacent fields share the smaller interior corners.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
pub enum FieldPosition {
    #[default]
    Standalone,
    First,
    Middle,
    Last,
}
/// Material decoration around MAUI's controlled editor. The editor retains ownership
/// of selection, IME composition, password protection and clipboard commands.
#[derive(maui::IntoElement)]
pub struct TextField {
    field: ui::TextField,
    id: ElementId,
    label: SharedString,
    hint: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    lines: usize,
    style: FieldStyle,
    position: FieldPosition,
    focus: Option<FocusHandle>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
}
impl TextField {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<String>,
        edit: impl Fn(String, &mut App) + 'static,
    ) -> Self {
        let id = id.into();
        Self {
            field: ui::TextField::new((id.clone(), "editor"), value.into(), edit),
            id,
            label: SharedString::default(),
            hint: None,
            invalid: false,
            disabled: false,
            read_only: false,
            lines: 1,
            style: FieldStyle::Outlined,
            position: FieldPosition::Standalone,
            focus: None,
            leading: None,
            trailing: None,
        }
    }
    pub fn label(mut self, s: impl Into<SharedString>) -> Self {
        self.label = s.into();
        self
    }
    pub fn placeholder(mut self, s: impl Into<String>) -> Self {
        self.field = self.field.placeholder(s);
        self
    }
    pub fn helper(mut self, s: impl Into<SharedString>) -> Self {
        self.hint = Some(s.into());
        self
    }
    pub fn error(mut self, s: impl Into<SharedString>) -> Self {
        self.invalid = true;
        self.helper(s)
    }
    pub fn style(mut self, kind: FieldStyle) -> Self {
        self.style = kind;
        self
    }
    pub fn position(mut self, position: FieldPosition) -> Self {
        self.position = position;
        self
    }
    pub fn configuration(mut self, config: TextInputConfiguration) -> Self {
        self.field = self.field.configuration(config);
        self
    }
    pub fn lines(mut self, n: usize) -> Self {
        self.lines = n.max(1);
        self.field = self.field.multiline(self.lines > 1);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self.field = self.field.disabled(disabled);
        self
    }
    pub fn read_only(mut self, read_only: bool) -> Self {
        self.read_only = read_only;
        self
    }
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus = Some(handle.clone());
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
    pub fn on_submit(mut self, submit: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.field = self.field.on_submit(submit);
        self
    }
}
fn field_focus(id: &ElementId, w: &mut Window, cx: &mut App) -> FocusHandle {
    w.use_keyed_state((id.clone(), "focus"), cx, |_, cx| {
        cx.focus_handle().tab_stop(true)
    })
    .read(cx)
    .clone()
}
impl RenderOnce for TextField {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let focus = self.focus.unwrap_or_else(|| field_focus(&self.id, w, cx));
        let focused = focus.is_focused(w);
        let stroke = if self.invalid {
            c.error
        } else if focused {
            c.primary
        } else {
            c.outline
        };
        let config = ui::TextFieldStyle {
            accent: c.primary,
            selection: c.primary.opacity(0.27),
            placeholder: c.on_surface_variant,
        };
        let mut editor = self
            .field
            .style(config)
            .read_only(self.read_only)
            .track_focus(&focus)
            .invalid(self.invalid)
            .edit_labels(MaterialStrings::current(w, cx).edit_menu)
            .edit_menu(move |items| {
                row()
                    .p(px(4.))
                    .bg(c.surface_container_high)
                    .rounded(px(t.corners.large))
                    .text_color(c.on_surface)
                    .type_style(t.typography.label_large)
                    .shadow_md()
                    .children(items.into_iter().map(|item| {
                        item.button
                            .p(px(10.))
                            .rounded(px(t.corners.small))
                            .hover(|s| s.bg(c.secondary_container))
                            .child(item.label)
                    }))
                    .into_any_element()
            });
        if !self.label.is_empty() {
            editor = editor.label(self.label.clone());
        }
        if let Some(hint) = self.hint.clone() {
            editor = editor.description(hint);
        }
        let h = t.typography.body_large.line_height;
        let frame = row()
            .w_full()
            .min_h(px(56.))
            .when(!self.disabled, |el| {
                el.on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    // The editor and any focusable trailing action get first refusal.
                    if !w.default_prevented() {
                        w.prevent_default();
                        focus.focus(w, cx);
                        if !self.read_only {
                            w.request_virtual_keyboard();
                        }
                    }
                })
            })
            .px(px(14.))
            .py(px(6.))
            .gap(px(10.))
            .text_color(c.on_surface)
            .type_style(t.typography.body_large)
            .line_height(px(h));
        let top = if matches!(self.position, FieldPosition::Middle | FieldPosition::Last) {
            t.corners.extra_small
        } else {
            t.corners.large
        };
        let bottom = if matches!(self.position, FieldPosition::First | FieldPosition::Middle) {
            t.corners.extra_small
        } else {
            t.corners.large
        };
        let frame = frame.rounded_t(px(top)).rounded_b(px(bottom));
        let frame = match self.style {
            FieldStyle::Outlined => frame
                .border_1()
                .when(focused, |el| el.border_2())
                .border_color(stroke),
            FieldStyle::Filled => frame
                .bg(c.surface_container_high)
                .when(focused || self.invalid, |el| {
                    el.border_2().border_color(stroke)
                }),
            FieldStyle::Search => frame
                .bg(c.surface_container_high)
                .rounded(px(t.corners.extra_large))
                .when(focused, |el| el.border_2().border_color(stroke)),
        };
        column()
            .id(self.id)
            .w_full()
            .gap(px(4.))
            .when(self.disabled, |el| el.opacity(0.45))
            .child(
                frame
                    .children(self.leading)
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .when(
                                !self.label.is_empty() && self.style != FieldStyle::Search,
                                |el| {
                                    el.child(
                                        div()
                                            .type_style(t.typography.body_small)
                                            .text_color(if focused || self.invalid {
                                                stroke
                                            } else {
                                                c.on_surface_variant
                                            })
                                            .child(self.label),
                                    )
                                },
                            )
                            .child(div().w_full().h(px(h * self.lines as f32)).child(editor)),
                    )
                    .children(self.trailing),
            )
            .when_some(self.hint, |el, s| {
                el.child(
                    div()
                        .px(px(14.))
                        .type_style(t.typography.body_small)
                        .text_color(if self.invalid {
                            c.error
                        } else {
                            c.on_surface_variant
                        })
                        .child(s),
                )
            })
    }
}

#[derive(maui::IntoElement)]
pub struct SearchBar(TextField);
impl SearchBar {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<String>,
        label: impl Into<SharedString>,
        edit: impl Fn(String, &mut App) + 'static,
    ) -> Self {
        let label = label.into();
        Self(
            TextField::new(id, value, edit)
                .placeholder(label.to_string())
                .label(label)
                .configuration(TextInputConfiguration {
                    input_action: TextInputAction::Search,
                    ..Default::default()
                })
                .style(FieldStyle::Search)
                .leading(Icon::Search),
        )
    }
    pub fn on_submit(mut self, submit: impl Fn(&str, &mut Window, &mut App) + 'static) -> Self {
        self.0 = self.0.on_submit(submit);
        self
    }
    pub fn trailing(mut self, child: impl IntoElement) -> Self {
        self.0 = self.0.trailing(child);
        self
    }
}
impl RenderOnce for SearchBar {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}

const VISIBLE_OPTIONS: usize = 6;

fn popup_state(
    id: &ElementId,
    focus: &FocusHandle,
    open_on_focus: bool,
    w: &mut Window,
    cx: &mut App,
) -> maui::Entity<ui::ListBoxState> {
    w.use_keyed_state((id.clone(), "suggestions"), cx, |w, cx| {
        if open_on_focus {
            cx.on_focus(focus, w, |s: &mut ui::ListBoxState, _, cx| {
                s.show(0);
                cx.notify()
            })
            .detach();
        }
        cx.on_blur(focus, w, |s: &mut ui::ListBoxState, _, cx| {
            if s.highlighted().is_some() {
                s.close();
                cx.notify()
            }
        })
        .detach();
        let mut state = ui::ListBoxState::default();
        if open_on_focus && focus.is_focused(w) {
            state.show(0)
        }
        state
    })
}

fn navigate(
    state: &maui::Entity<ui::ListBoxState>,
    e: &maui::KeyDownEvent,
    n: usize,
    editable: bool,
    w: &mut Window,
    cx: &mut App,
) {
    if !e.keystroke.modifiers.modified() && !w.default_prevented() {
        state.update(cx, |s, cx| {
            if s.navigate(&e.keystroke.key, n, VISIBLE_OPTIONS, editable) {
                w.prevent_default();
                cx.stop_propagation();
                cx.notify()
            }
        });
    }
}

type TextChange = Rc<dyn Fn(String, &mut App)>;

/// A controlled editor with a virtualized suggestion popup. Store [Suggestions]
/// in your view for large datasets and pass a clone to share its search index.
#[derive(maui::IntoElement)]
pub struct Autocomplete {
    id: ElementId,
    value: String,
    label: SharedString,
    options: Suggestions,
    change: TextChange,
    limit: usize,
    filter: bool,
    disabled: bool,
    focus: Option<FocusHandle>,
}
impl Autocomplete {
    pub fn new(
        id: impl Into<ElementId>,
        value: impl Into<String>,
        options: impl Into<Suggestions>,
        change: impl Fn(String, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            value: value.into(),
            label: SharedString::default(),
            options: options.into(),
            change: Rc::new(change),
            limit: usize::MAX,
            filter: true,
            disabled: false,
            focus: None,
        }
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    /// Limit the total number of matches. The popup only lays out visible rows.
    pub fn limit(mut self, count: usize) -> Self {
        self.limit = count;
        self
    }
    /// Disable local matching for server results or application-defined ranking.
    pub fn filter(mut self, enabled: bool) -> Self {
        self.filter = enabled;
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}
impl RenderOnce for Autocomplete {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = self.focus.unwrap_or_else(|| field_focus(&self.id, w, cx));
        let state = popup_state(&self.id, &focus, true, w, cx);
        let focused = !self.disabled && focus.is_focused(w);
        let query = if self.filter { self.value.as_str() } else { "" };
        let matches = if focused {
            state.update(cx, |s, cx| s.options(&self.options, query, self.limit, cx))
        } else {
            None
        };
        let edit_state = state.clone();
        let change = self.change.clone();
        let input = TextField::new("entry", self.value, move |value, cx| {
            edit_state.update(cx, |s, cx| {
                s.show(0);
                cx.notify();
            });
            change(value, cx);
        })
        .disabled(self.disabled)
        .label(self.label.clone())
        .track_focus(&focus);
        let mut root = column()
            .id(self.id)
            .w_full()
            .relative()
            .role(Role::ComboBox)
            .aria_label(self.label.clone())
            .aria_disabled(self.disabled)
            .aria_expanded(matches.as_ref().is_some_and(|s| !s.is_empty()));
        let Some(options) = matches.filter(|m| !m.is_empty()) else {
            if focused && state.read(cx).highlighted().is_some() {
                root = root.on_key_down(move |e, w, cx| {
                    if e.keystroke.key == "escape" && !e.keystroke.modifiers.modified() {
                        state.update(cx, |s, cx| {
                            s.close();
                            cx.notify()
                        });
                        w.prevent_default();
                        cx.stop_propagation();
                    }
                });
            } else if focused {
                let reopen = state.clone();
                root = root
                    .on_mouse_down(MouseButton::Left, move |_, _, cx| {
                        reopen.update(cx, |s, cx| {
                            s.show(0);
                            cx.notify();
                        });
                    })
                    .on_key_down(move |e, w, cx| {
                        if matches!(e.keystroke.key.as_str(), "up" | "down")
                            && !e.keystroke.modifiers.modified()
                        {
                            w.prevent_default();
                            cx.stop_propagation();
                            state.update(cx, |s, cx| {
                                s.show(0);
                                cx.notify();
                            });
                        }
                    });
            }
            return root.child(input);
        };
        let n = options.len();
        let index = state.read(cx).highlighted().unwrap_or(0).min(n - 1);
        let selected = options.get(index).unwrap().clone();
        let commit = {
            let state = state.clone();
            Rc::new(move |text: String, cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.close();
                    cx.notify();
                });
                (self.change)(text, cx);
            })
        };
        let pick = commit.clone();
        let popup = option_popup(
            self.label,
            options,
            index,
            &state,
            cx,
            Theme::current(w, cx),
            move |_, text, _, cx| commit(text.to_string(), cx),
        );
        root.child(input.on_submit(move |_, _, cx| pick(selected.to_string(), cx)))
            .on_key_down(move |event, w, cx| navigate(&state, event, n, true, w, cx))
            .child(popup)
    }
}

/// A single selection without a text editor. The callback receives the
/// original option index so equal labels remain distinct.
#[derive(maui::IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    label: SharedString,
    options: Suggestions,
    selected: Option<usize>,
    change: Change<usize>,
    disabled: bool,
    focus: Option<FocusHandle>,
}
impl DropdownMenu {
    pub fn new(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        options: impl Into<Suggestions>,
        selected: Option<usize>,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            options: options.into(),
            selected,
            change: Rc::new(change),
            disabled: false,
            focus: None,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
}
impl RenderOnce for DropdownMenu {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = self.focus.unwrap_or_else(|| field_focus(&self.id, w, cx));
        let state = popup_state(&self.id, &focus, false, w, cx);
        let t = Theme::current(w, cx);
        let c = t.colors;
        let options = self.options.matching("", usize::MAX);
        let n = options.len();
        let disabled = self.disabled || n == 0;
        let selected = self.selected.filter(|&i| i < n);
        let label = selected
            .and_then(|i| options.get(i))
            .cloned()
            .unwrap_or_default();
        let expanded = !disabled && focus.is_focused(w) && state.read(cx).highlighted().is_some();
        let index = state
            .read(cx)
            .highlighted()
            .filter(|&i| i < n)
            .or(selected)
            .unwrap_or(0);
        let choose = {
            let state = state.clone();
            move |i: usize, w: &mut Window, cx: &mut App| {
                state.update(cx, |s, cx| {
                    s.close();
                    cx.notify()
                });
                if selected != Some(i) {
                    (self.change)(i, w, cx)
                }
            }
        };
        let button = {
            let state = state.clone();
            let commit = choose.clone();
            let focus = focus.clone();
            move |e: &ClickEvent, w: &mut Window, cx: &mut App| {
                if expanded && e.is_keyboard() {
                    return commit(index, w, cx);
                }
                focus.focus(w, cx);
                state.update(cx, |s, cx| {
                    if expanded {
                        s.close()
                    } else {
                        s.show(selected.unwrap_or(0))
                    }
                    cx.notify()
                });
            }
        };
        let mut root = ui::pressable(
            self.id,
            Role::ComboBox,
            self.label.clone(),
            disabled,
            button,
        )
        .relative()
        .w_full()
        .flex()
        .items_center()
        .min_h(px(56.))
        .gap(px(10.))
        .px(px(14.))
        .py(px(6.))
        .rounded(px(t.corners.small))
        .border_1()
        .border_color(c.outline)
        .text_color(c.on_surface)
        .aria_expanded(expanded)
        .aria_value(label.clone())
        .when(disabled, |el| el.opacity(0.38))
        .child(
            column()
                .flex_1()
                .min_w_0()
                .child(
                    div()
                        .truncate()
                        .text_color(if expanded {
                            c.primary
                        } else {
                            c.on_surface_variant
                        })
                        .text_size(px(if selected.is_some() {
                            t.typography.label_large.size
                        } else {
                            t.typography.body_large.size
                        }))
                        .child(self.label.clone()),
                )
                .when(selected.is_some(), |el| {
                    el.child(
                        div()
                            .truncate()
                            .type_style(t.typography.body_large)
                            .child(label),
                    )
                }),
        )
        .child(if expanded { Icon::Up } else { Icon::Down });
        if disabled {
            return root;
        }
        if expanded {
            root = root.child(option_popup(
                self.label,
                options,
                index,
                &state,
                cx,
                t,
                move |i, _, w, cx| choose(i, w, cx),
            ));
        }
        root.track_focus(&focus)
            .focus(|s| s.border_2().border_color(c.primary))
            .hover(|s| s.bg(c.on_surface.opacity(t.hover_opacity)))
            .on_key_down(move |e, w, cx| {
                if expanded {
                    navigate(&state, e, n, false, w, cx);
                } else if !e.keystroke.modifiers.modified()
                    && !w.default_prevented()
                    && matches!(e.keystroke.key.as_str(), "up" | "down" | "home" | "end")
                {
                    let start = match e.keystroke.key.as_str() {
                        "end" => n - 1,
                        "home" => 0,
                        "up" => selected.unwrap_or(n - 1),
                        _ => selected.unwrap_or(0),
                    };
                    w.prevent_default();
                    cx.stop_propagation();
                    state.update(cx, |s, cx| {
                        s.show(start);
                        cx.notify()
                    });
                }
            })
    }
}

fn option_popup(
    label: SharedString,
    options: ui::SuggestionMatches,
    index: usize,
    state: &maui::Entity<ui::ListBoxState>,
    cx: &App,
    theme: Theme,
    commit: impl Fn(usize, &SharedString, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let c = theme.colors;
    let height = px((theme.typography.body_large.line_height + 16.).max(44.));
    let n = options.len();
    let commit = Rc::new(commit);
    let list = ListView::new("matches", n, move |i, _, _| {
        let commit = commit.clone();
        let text = options.get(i).unwrap().clone();
        let source = options.source_index(i).unwrap();
        row()
            .id(i)
            .role(Role::ListBoxOption)
            .aria_selected(i == index)
            .aria_label(text.clone())
            .aria_position_in_set(i + 1)
            .aria_size_of_set(n)
            .h(height)
            .w_full()
            .px(px(12.))
            .cursor_pointer()
            .when(i == index, |el| {
                el.aria_active_descendant()
                    .bg(c.secondary_container)
                    .text_color(c.on_secondary_container)
            })
            .hover(|el| {
                el.bg(c.primary_container)
                    .text_color(c.on_primary_container)
            })
            .child(div().flex_1().min_w_0().truncate().child(text.clone()))
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation()
            })
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                commit(source, &text, w, cx)
            })
    })
    .track(state.read(cx).scroll());
    let state = state.clone();
    ui::dropdown(
        height * n.min(VISIBLE_OPTIONS) as f32 + px(8.),
        div()
            .id("options")
            .size_full()
            .role(Role::ListBox)
            .aria_label(label)
            .bg(c.surface_container_high)
            .text_color(c.on_surface)
            .type_style(theme.typography.body_large)
            .rounded(px(theme.corners.small))
            .when(theme.elevation, |el| el.shadow_md())
            .p(px(4.))
            .child(list),
    )
    .on_dismiss(move |_, cx| {
        state.update(cx, |s, cx| {
            s.close();
            cx.notify()
        })
    })
    .into_any_element()
}
