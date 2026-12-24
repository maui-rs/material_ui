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
    limit: Option<usize>,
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
            limit: None,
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
    pub fn controller(mut self, controller: &ui::TextController) -> Self {
        self.field = self.field.controller(controller);
        self
    }
    pub fn formatter(mut self, format: impl Fn(&str) -> String + 'static) -> Self {
        self.field = self.field.formatter(format);
        self
    }
    pub fn max_length(mut self, n: usize) -> Self {
        self.limit = Some(n);
        self.field = self.field.max_length(n);
        self
    }
    pub fn autofill(mut self, hint: &'static str) -> Self {
        self.field = self.field.autofill(hint);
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
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let focus = self.focus.unwrap_or_else(|| field_focus(&self.id, w, cx));
        let focused = focus.is_focused(w);
        let focus_amount = t.motion.state((self.id.clone(), "focused"), focused, w, cx);
        let error_amount = t
            .motion
            .state((self.id.clone(), "error"), self.invalid, w, cx);
        let accent = t.input.focus.unwrap_or(c.primary);
        let stroke = mix_color(
            mix_color(c.outline, accent, focus_amount),
            c.error,
            error_amount,
        );
        let label_color = mix_color(
            mix_color(c.on_surface_variant, accent, focus_amount),
            c.error,
            error_amount,
        );
        let config = ui::TextFieldStyle {
            accent: c.primary,
            selection: c.primary.opacity(0.27),
            placeholder: c.on_surface_variant,
        };
        let count = self
            .limit
            .map(|n| format!("{} / {n}", self.field.character_count()));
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
        if let Some(count) = count {
            self.hint = Some(match self.hint.take() {
                Some(s) => format!("{s}   {count}").into(),
                None => count.into(),
            });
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
            t.input.radius.unwrap_or(t.corners.large)
        };
        let bottom = if matches!(self.position, FieldPosition::First | FieldPosition::Middle) {
            t.corners.extra_small
        } else {
            t.input.radius.unwrap_or(t.corners.large)
        };
        let frame = frame.rounded_t(px(top)).rounded_b(px(bottom));
        let frame = match self.style {
            FieldStyle::Outlined => frame.border(px(1. + focus_amount)).border_color(stroke),
            FieldStyle::Filled => frame
                .bg(t.input.fill.unwrap_or(c.surface_container_high))
                .border(px(2. * focus_amount.max(error_amount)))
                .border_color(stroke),
            FieldStyle::Search => frame
                .bg(t.input.fill.unwrap_or(c.surface_container_high))
                .rounded(px(t.corners.extra_large))
                .border(px(2. * focus_amount))
                .border_color(stroke),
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
                                            .text_color(label_color)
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
                        .text_color(mix_color(c.on_surface_variant, c.error, error_amount))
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
    options: &ui::SuggestionMatches,
    rows: &Rows,
    editable: bool,
    w: &mut Window,
    cx: &mut App,
) {
    if !e.keystroke.modifiers.modified() && !w.default_prevented() {
        state.update(cx, |s, cx| {
            if s.navigate(&e.keystroke.key, options.len(), VISIBLE_OPTIONS, editable) {
                if let Some(index) = s.highlighted() {
                    let back = matches!(e.keystroke.key.as_str(), "up" | "pageup" | "end");
                    if let Some(next) = rows.enabled(options, index, back) {
                        s.show(next)
                    }
                }
                w.prevent_default();
                cx.stop_propagation();
                cx.notify()
            }
        });
    }
}

mod entries;
use entries::Rows;
pub use entries::*;

type TextChange = Rc<dyn Fn(String, &mut App)>;

/// A controlled editor with a virtualized suggestion popup. Store [Suggestions]
/// in your view for large datasets and pass a clone to share its search index.
#[derive(maui::IntoElement)]
pub struct Autocomplete {
    id: ElementId,
    value: String,
    label: SharedString,
    options: Suggestions,
    rows: Rows,
    change: TextChange,
    limit: usize,
    filter: bool,
    search: bool,
    select: Option<Change<usize>>,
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
            rows: Rows::default(),
            change: Rc::new(change),
            limit: usize::MAX,
            filter: true,
            search: false,
            select: None,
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
        let can_clear = self.search && !self.value.is_empty() && !self.disabled;
        let clear = self.change.clone();
        let tracker = state.clone();
        let field_focus = focus.clone();
        let strings = *MaterialStrings::current(w, cx);
        let input = TextField::new("entry", self.value, move |value, cx| {
            edit_state.update(cx, |s, cx| {
                s.show(0);
                cx.notify();
            });
            change(value, cx);
        })
        .disabled(self.disabled)
        .label(self.label.clone())
        .when(can_clear, |f| {
            f.trailing(
                IconButton::new("clear", strings.clear, Icon::Close).on_click(move |_, w, cx| {
                    clear(String::new(), cx);
                    field_focus.focus(w, cx);
                    tracker.update(cx, |s, cx| {
                        s.show(0);
                        cx.notify()
                    });
                }),
            )
        })
        .when(self.search, |f| {
            f.style(FieldStyle::Search).leading(Icon::Search)
        })
        .track_focus(&focus);
        let commit = {
            let state = state.clone();
            Rc::new(
                move |i: usize, text: String, w: &mut Window, cx: &mut App| {
                    state.update(cx, |s, cx| {
                        s.close();
                        cx.notify();
                    });
                    (self.change)(text, cx);
                    if let Some(select) = &self.select {
                        select(i, w, cx)
                    }
                },
            )
        };
        let pick = commit.clone();
        let t = Theme::current(w, cx);
        let options = matches.filter(|m| !m.is_empty()).map(|options| {
            let n = options.len();
            let index = self
                .rows
                .enabled(
                    &options,
                    state.read(cx).highlighted().unwrap_or(0).min(n - 1),
                    false,
                )
                .unwrap_or(n);
            (self.rows.clone(), options, index)
        });
        let popup = t
            .motion
            .popup((self.id.clone(), "options"), options.clone(), w, cx)
            .map(|(frame, data)| {
                option_popup(
                    self.label.clone(),
                    data,
                    &state,
                    cx,
                    t,
                    frame,
                    move |i, text, w, cx| commit(i, text.to_string(), w, cx),
                )
            });
        let mut root = column()
            .id(self.id)
            .w_full()
            .relative()
            .role(Role::ComboBox)
            .aria_label(self.label.clone())
            .aria_disabled(self.disabled)
            .aria_expanded(options.is_some())
            .children(popup);
        let Some((_, options, index)) = options else {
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
        let selected = options.source_index(index).zip(options.get(index).cloned());
        root.child(input.on_submit(move |_, w, cx| {
            if let Some((i, text)) = &selected {
                pick(*i, text.to_string(), w, cx)
            }
        }))
        .on_key_down(move |event, w, cx| navigate(&state, event, &options, &self.rows, true, w, cx))
    }
}

/// A single selection without a text editor. The callback receives the
/// original option index so equal labels remain distinct.
#[derive(maui::IntoElement)]
pub struct DropdownMenu {
    id: ElementId,
    label: SharedString,
    options: Suggestions,
    rows: Rows,
    selected: Option<usize>,
    searchable: bool,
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
            rows: Rows::default(),
            selected,
            searchable: false,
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
        let focus = self
            .focus
            .clone()
            .unwrap_or_else(|| field_focus(&self.id, w, cx));
        if self.searchable {
            return self.render_search(focus, w, cx).into_any_element();
        }
        let state = popup_state(&self.id, &focus, false, w, cx);
        let t = Theme::current(w, cx);
        let c = t.colors;
        let options = self.options.matching("", usize::MAX);
        let n = options.len();
        let disabled = self.disabled || n == 0 || self.rows.enabled(&options, 0, false).is_none();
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
        let index = self.rows.enabled(&options, index, false).unwrap_or(index);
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
                        s.show(index)
                    }
                    cx.notify()
                });
            }
        };
        let popup = t.motion.popup(
            (self.id.clone(), "options"),
            expanded.then(|| (self.rows.clone(), options.clone(), index)),
            w,
            cx,
        );
        let active = popup.as_ref().map_or(0., |(frame, _)| frame.progress);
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
        .border_color(mix_color(c.outline, c.primary, active))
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
                        .text_color(mix_color(c.on_surface_variant, c.primary, active))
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
        .child(icon_pair(
            Icon::Down.into_any_element(),
            Icon::Up.into_any_element(),
            24.,
            active,
        ));
        if let Some((frame, data)) = popup {
            root = root.child(option_popup(
                self.label,
                data,
                &state,
                cx,
                t,
                frame,
                move |i, _, w, cx| choose(i, w, cx),
            ));
        }
        if disabled {
            return root.into_any_element();
        }
        root.track_focus(&focus)
            .focus(|s| s.border_2().border_color(c.primary))
            .hover(|s| s.bg(c.on_surface.opacity(t.hover_opacity)))
            .on_key_down(move |e, w, cx| {
                if expanded {
                    navigate(&state, e, &options, &self.rows, false, w, cx);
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
                        s.show(
                            self.rows
                                .enabled(&options, start, e.keystroke.key == "end")
                                .unwrap_or(start),
                        );
                        cx.notify()
                    });
                }
            })
            .into_any_element()
    }
}

fn option_list(
    (rows, options): (Rows, ui::SuggestionMatches),
    index: usize,
    state: &maui::Entity<ui::ListBoxState>,
    cx: &App,
    theme: Theme,
    commit: impl Fn(usize, &SharedString, &mut Window, &mut App) + 'static,
) -> ListView {
    let c = theme.colors;
    let height = px((theme.typography.body_large.line_height + 16.).max(44.));
    let n = options.len();
    let commit = Rc::new(commit);
    ListView::new("matches", n, move |i, w, cx| {
        let commit = commit.clone();
        let text = options.get(i).unwrap().clone();
        let source = options.source_index(i).unwrap();
        let disabled = rows.disabled(source);
        let selected = i == index && !disabled;
        let active = theme.motion.state(("highlight", source), selected, w, cx);
        row()
            .id(i)
            .control_style(true)
            .role(Role::ListBoxOption)
            .aria_disabled(disabled)
            .when(disabled, |el| el.opacity(0.38))
            .aria_selected(selected)
            .aria_label(text.clone())
            .aria_position_in_set(i + 1)
            .aria_size_of_set(n)
            .h(height)
            .w_full()
            .px(px(12.))
            .cursor_pointer()
            .when(selected, |el| el.aria_active_descendant())
            .bg(c.secondary_container.opacity(active))
            .text_color(mix_color(c.on_surface, c.on_secondary_container, active))
            .hover(|el| {
                el.bg(c.primary_container)
                    .text_color(c.on_primary_container)
            })
            .child(rows.render(source, &text))
            .on_mouse_down(MouseButton::Left, |_, w, cx| {
                w.prevent_default();
                cx.stop_propagation()
            })
            .on_click(move |_, w, cx| {
                cx.stop_propagation();
                if !disabled {
                    commit(source, &text, w, cx)
                }
            })
    })
    .track(state.read(cx).scroll())
}

fn option_popup(
    label: SharedString,
    (rows, options, index): (Rows, ui::SuggestionMatches, usize),
    state: &maui::Entity<ui::ListBoxState>,
    cx: &App,
    theme: Theme,
    frame: SurfaceFrame,
    commit: impl Fn(usize, &SharedString, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let c = theme.colors;
    let height = px((theme.typography.body_large.line_height + 16.).max(44.));
    let n = options.len();
    let list = option_list((rows, options), index, state, cx, theme, commit);
    let state = state.clone();
    let panel = div()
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
        .child(list);
    frame.content(
        ui::dropdown(
            height * n.min(VISIBLE_OPTIONS) as f32 + px(8.),
            panel.opacity(frame.progress),
        )
        .on_dismiss(move |_, cx| {
            state.update(cx, |s, cx| {
                s.close();
                cx.notify()
            })
        }),
    )
}
