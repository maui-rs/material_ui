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
pub use maui::ui::TextEditingValue;
#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub enum FloatingLabelBehavior {
    #[default]
    Auto,
    Always,
    Never,
}
/// Reusable field decoration. Individual builder calls can override these values.
#[derive(Clone, Default)]
pub struct InputDecoration {
    pub label: SharedString,
    pub placeholder: String,
    pub helper: Option<SharedString>,
    pub error: Option<SharedString>,
    pub style: FieldStyle,
    pub floating_label: FloatingLabelBehavior,
}
type Counter = Box<dyn FnOnce(usize, Option<usize>) -> AnyElement>;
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
    max_lines: Option<usize>,
    float: FloatingLabelBehavior,
    counter: Option<Counter>,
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
            max_lines: None,
            float: Default::default(),
            counter: None,
            style: FieldStyle::Outlined,
            position: FieldPosition::Standalone,
            focus: None,
            leading: None,
            trailing: None,
        }
    }
    pub fn decoration(mut self, d: InputDecoration) -> Self {
        self = self
            .label(d.label)
            .placeholder(d.placeholder)
            .style(d.style)
            .floating_label(d.floating_label);
        if let Some(helper) = d.helper {
            self = self.helper(helper)
        }
        if let Some(error) = d.error {
            self = self.error(error)
        }
        self
    }
    pub fn floating_label(mut self, behavior: FloatingLabelBehavior) -> Self {
        self.float = behavior;
        self
    }
    pub fn counter<E: IntoElement>(
        mut self,
        build: impl FnOnce(usize, Option<usize>) -> E + 'static,
    ) -> Self {
        self.counter = Some(Box::new(move |count, max| {
            build(count, max).into_any_element()
        }));
        self
    }
    pub fn edit_filter(
        mut self,
        filter: impl Fn(&TextEditingValue, TextEditingValue) -> TextEditingValue + 'static,
    ) -> Self {
        self.field = self.field.edit_filter(filter);
        self
    }
    pub fn on_selection_change(
        mut self,
        observe: impl Fn(std::ops::Range<usize>, &mut App) + 'static,
    ) -> Self {
        self.field = self.field.on_selection_change(observe);
        self
    }
    /// Grow with measured content, including soft wraps.
    pub fn line_range(mut self, min: usize, max: usize) -> Self {
        self.lines = min.max(1);
        self.max_lines = Some(max.max(self.lines));
        self.field = self.field.multiline(max.max(self.lines) > 1);
        self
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
    pub fn suggestions(mut self, enabled: bool) -> Self {
        self.field = self.field.suggestions(enabled);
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
        self.max_lines = None;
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
        let config = ui::TextFieldStyle {
            accent: c.primary,
            selection: c.primary.opacity(0.27),
            placeholder: c.on_surface_variant,
        };
        let length = self.field.character_count();
        let custom = self.counter.map(|f| f(length, self.limit));
        let count = self
            .limit
            .filter(|_| custom.is_none())
            .map(|n| format!("{length} / {n}"));
        if let Some(max) = self.max_lines {
            let rows = w.use_keyed_state((self.id.clone(), "line-count"), cx, |_, _| self.lines);
            self.lines = (*rows.read(cx)).clamp(self.lines, max);
            self.field = self.field.on_line_count(move |n, cx| {
                rows.update(cx, |v, cx| {
                    if *v != n {
                        *v = n;
                        cx.notify()
                    }
                });
            });
        }
        let labelled = !self.label.is_empty() && self.style != FieldStyle::Search;
        if labelled && length == 0 && !focused {
            self.field = self.field.placeholder(String::new())
        }
        let mut editor = self
            .field
            .style(config)
            .magnifier(move |left, right| {
                row()
                    .w(px(128.))
                    .h(px(48.))
                    .px(px(4.))
                    .bg(c.surface_container_high)
                    .text_color(c.on_surface)
                    .border_1()
                    .border_color(c.outline_variant)
                    .rounded_full()
                    .shadow_md()
                    .type_style(t.typography.title_large)
                    .child(
                        row()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .justify_end()
                            .child(div().flex_none().child(left.to_owned())),
                    )
                    .child(div().w(px(2.)).h(px(26.)).bg(c.primary))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .whitespace_nowrap()
                            .overflow_hidden()
                            .child(right.to_owned()),
                    )
            })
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

        InputDecorator {
            id: self.id,
            child: editor.into_any_element(),
            label: self.label,
            hint: self.hint,
            invalid: self.invalid,
            disabled: self.disabled,
            read_only: self.read_only,
            lines: Some(self.lines),
            float: self.float,
            style: self.style,
            position: self.position,
            focus: Some(focus),
            leading: self.leading,
            trailing: self.trailing,
            counter: custom,
            empty: length == 0,
            focused: None,
            placeholder: String::new(),
        }
    }
}

/// Material field chrome around an arbitrary child, including a custom editor.
/// A custom child owns its accessible name, edit behavior and focus handle.
#[derive(maui::IntoElement)]
pub struct InputDecorator {
    id: ElementId,
    child: AnyElement,
    label: SharedString,
    placeholder: String,
    hint: Option<SharedString>,
    invalid: bool,
    disabled: bool,
    read_only: bool,
    empty: bool,
    focused: Option<bool>,
    lines: Option<usize>,
    float: FloatingLabelBehavior,
    style: FieldStyle,
    position: FieldPosition,
    focus: Option<FocusHandle>,
    leading: Option<AnyElement>,
    trailing: Option<AnyElement>,
    counter: Option<AnyElement>,
}
impl InputDecoration {
    pub fn wrap(self, id: impl Into<ElementId>, child: impl IntoElement) -> InputDecorator {
        InputDecorator::new(id, self, child)
    }
}
impl InputDecorator {
    pub fn new(
        id: impl Into<ElementId>,
        decoration: InputDecoration,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            child: child.into_any_element(),
            label: decoration.label,
            placeholder: decoration.placeholder,
            invalid: decoration.error.is_some(),
            hint: decoration.error.or(decoration.helper),
            disabled: false,
            read_only: true,
            empty: false,
            focused: None,
            lines: None,
            float: decoration.floating_label,
            style: decoration.style,
            position: FieldPosition::Standalone,
            focus: None,
            leading: None,
            trailing: None,
            counter: None,
        }
    }
    pub fn empty(mut self, empty: bool) -> Self {
        self.empty = empty;
        self
    }
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = Some(focused);
        self
    }
    pub fn track_focus(mut self, focus: &FocusHandle) -> Self {
        self.focus = Some(focus.clone());
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn position(mut self, position: FieldPosition) -> Self {
        self.position = position;
        self
    }
    pub fn leading(mut self, child: impl IntoElement) -> Self {
        self.leading = Some(child.into_any_element());
        self
    }
    pub fn trailing(mut self, child: impl IntoElement) -> Self {
        self.trailing = Some(child.into_any_element());
        self
    }
    pub fn counter(mut self, child: impl IntoElement) -> Self {
        self.counter = Some(child.into_any_element());
        self
    }
}
impl RenderOnce for InputDecorator {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let focus = self.focus;
        let focused = !self.disabled
            && self
                .focused
                .unwrap_or_else(|| focus.as_ref().is_some_and(|h| h.contains_focused(w, cx)));
        let labelled = !self.label.is_empty() && self.style != FieldStyle::Search;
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
        let floating = labelled && self.float != FloatingLabelBehavior::Never;
        let rise = if self.float == FloatingLabelBehavior::Always {
            1.
        } else if self.float == FloatingLabelBehavior::Never {
            0.
        } else {
            t.motion
                .state((self.id.clone(), "label"), focused || !self.empty, w, cx)
        };
        let h = t.typography.body_large.line_height;
        let accessory = |child: AnyElement| {
            if self.disabled {
                ui::inert(child).into_any_element()
            } else {
                child
            }
        };
        let frame = row()
            .w_full()
            .min_h(px(56.))
            .when(!self.disabled, |el| {
                el.on_mouse_down(MouseButton::Left, move |_, w, cx| {
                    // The editor and any focusable trailing action get first refusal.
                    if !w.default_prevented()
                        && let Some(focus) = &focus
                    {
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
        let gap = Rc::new(std::cell::Cell::new(None::<maui::Bounds<maui::Pixels>>));
        let label_bounds = gap.clone();
        let frame = frame.relative().rounded_t(px(top)).rounded_b(px(bottom));
        let frame = match self.style {
            FieldStyle::Outlined => {
                let width = px(1. + focus_amount);
                let corners = maui::Corners {
                    top_left: px(top),
                    top_right: px(top),
                    bottom_left: px(bottom),
                    bottom_right: px(bottom),
                };
                // Measure the actual shaped label in prepaint. Clip only the top stroke
                // so transparent fields work on a card, an image or a tinted surface.
                let outline = maui::canvas(
                    |_, _, _| {},
                    move |b, _, w, _| {
                        let paint = |w: &mut Window| {
                            w.paint_quad(maui::quad(
                                b,
                                corners,
                                maui::transparent_black(),
                                width,
                                stroke,
                                Default::default(),
                            ))
                        };
                        if let Some(label) = gap.get()
                            && label.top() < b.top() + width
                        {
                            let y = b.top() + width + px(1.);
                            for (a, z) in [
                                (b.origin, maui::point(label.left(), y)),
                                (
                                    maui::point(label.right(), b.top()),
                                    maui::point(b.right(), y),
                                ),
                                (maui::point(b.left(), y), b.bottom_right()),
                            ] {
                                let bounds = maui::Bounds::from_corners(a, z);
                                if !bounds.is_empty() {
                                    w.with_content_mask(Some(maui::ContentMask { bounds }), paint)
                                }
                            }
                        } else {
                            paint(w)
                        }
                    },
                )
                .absolute()
                .top_0()
                .bottom_0()
                .left_0()
                .right_0();
                frame.child(outline)
            }
            FieldStyle::Filled => frame
                .bg(t.input.fill.unwrap_or(c.surface_container_high))
                .border(px(2. * focus_amount.max(error_amount)))
                .border_color(stroke),
            FieldStyle::Search => frame
                .bg(t
                    .search
                    .background
                    .or(t.input.fill)
                    .unwrap_or(c.surface_container_high))
                .rounded(px(t.search.radius.unwrap_or(t.corners.extra_large)))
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
                    .children(self.leading.map(accessory))
                    .child(
                        column()
                            .flex_1()
                            .min_w_0()
                            .relative()
                            .when(floating && self.style == FieldStyle::Filled, |el| {
                                el.pt(px(t.typography.body_small.line_height))
                            })
                            .when(labelled && (floating || (self.empty && !focused)), |el| {
                                let small = t.typography.body_small;
                                let normal = t.typography.body_large;
                                let start = if self.style == FieldStyle::Filled && floating {
                                    small.line_height * 0.5
                                } else {
                                    0.
                                };
                                let top = if self.style == FieldStyle::Outlined {
                                    -(small.line_height * 0.5
                                        + (56. - h * self.lines.unwrap_or(1) as f32).max(12.) * 0.5)
                                } else {
                                    0.
                                };
                                let mut style = normal;
                                style.size += (small.size - normal.size) * rise;
                                style.line_height +=
                                    (small.line_height - normal.line_height) * rise;
                                el.child(
                                    div()
                                        .absolute()
                                        .top(px(start + (top - start) * rise))
                                        .max_w_full()
                                        .when(
                                            self.style == FieldStyle::Outlined && rise > 0.,
                                            |e| {
                                                e.px(px(4. * rise)).child(
                                                    maui::canvas(
                                                        move |bounds, _, _| {
                                                            label_bounds.set(Some(bounds))
                                                        },
                                                        |_, _, _, _| {},
                                                    )
                                                    .absolute()
                                                    .top_0()
                                                    .bottom_0()
                                                    .left_0()
                                                    .right_0(),
                                                )
                                            },
                                        )
                                        .type_style(style)
                                        .text_color(label_color)
                                        .truncate()
                                        .child(self.label),
                                )
                            })
                            .child(
                                div()
                                    .w_full()
                                    .relative()
                                    .when_some(self.lines, |el, lines| el.h(px(h * lines as f32)))
                                    .when(self.lines.is_none(), |el| el.min_h(px(h)))
                                    .when(
                                        self.empty
                                            && !self.placeholder.is_empty()
                                            && (!labelled
                                                || focused
                                                || self.float == FloatingLabelBehavior::Always),
                                        |el| {
                                            el.child(
                                                div()
                                                    .absolute()
                                                    .text_color(c.on_surface_variant)
                                                    .child(self.placeholder),
                                            )
                                        },
                                    )
                                    .child(if self.lines.is_none() {
                                        accessory(self.child)
                                    } else {
                                        self.child
                                    }),
                            ),
                    )
                    .children(self.trailing.map(accessory)),
            )
            .children(self.counter)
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

/// Bindings for replacing or decorating the autocomplete editor. A custom
/// input should share the focus handle and forward edits and submissions.
pub struct AutocompleteEditor {
    pub field: TextField,
    pub value: String,
    pub focus: FocusHandle,
    pub label: SharedString,
    pub disabled: bool,
    pub change: TextChange,
    pub submit: WindowCallback,
}
type EditorBuilder = Box<dyn FnOnce(AutocompleteEditor) -> AnyElement>;

/// A controlled editor with a virtualized suggestion popup. Store [Suggestions]
/// in your view for large datasets and pass a clone to share its search index.
#[derive(maui::IntoElement)]
pub struct Autocomplete {
    editor: Option<EditorBuilder>,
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
    menu: Option<MenuController>,
    geometry: PopupGeometry,
    focus: Option<FocusHandle>,
}
impl Autocomplete {
    pub fn editor<E: IntoElement>(
        mut self,
        build: impl FnOnce(AutocompleteEditor) -> E + 'static,
    ) -> Self {
        self.editor = Some(Box::new(move |editor| build(editor).into_any_element()));
        self
    }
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
            editor: None,
            options: options.into(),
            rows: Rows::default(),
            change: Rc::new(change),
            limit: usize::MAX,
            filter: true,
            search: false,
            select: None,
            disabled: false,
            menu: None,
            geometry: Default::default(),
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
    pub fn menu_controller(mut self, controller: &MenuController) -> Self {
        self.menu = Some(controller.clone());
        self
    }
    pub fn menu_size(mut self, width: Option<f32>, max_height: f32) -> Self {
        self.geometry = PopupGeometry {
            width: width.map(|v| v.max(1.)),
            max_height: Some(max_height.max(1.)),
        };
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
#[derive(Default, Clone, Copy)]
struct PopupGeometry {
    width: Option<f32>,
    max_height: Option<f32>,
}
fn bind_menu(
    menu: Option<MenuController>,
    focus: &FocusHandle,
    state: &maui::Entity<ui::ListBoxState>,
    initial: Option<usize>,
) {
    if let Some(menu) = menu {
        let weak = state.downgrade();
        let focus = focus.clone();
        menu.bind(move |open, w, cx| {
            if let Some(state) = weak.upgrade() {
                if open && initial.is_some() {
                    focus.focus(w, cx);
                }
                state.update(cx, |s, cx| {
                    if let Some(i) = initial.filter(|_| open) {
                        s.show(i)
                    } else {
                        s.close()
                    }
                    cx.notify()
                });
            }
        });
    }
}
impl RenderOnce for Autocomplete {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus = self.focus.unwrap_or_else(|| field_focus(&self.id, w, cx));
        let state = popup_state(&self.id, &focus, true, w, cx);
        bind_menu(self.menu, &focus, &state, (!self.disabled).then_some(0));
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
        let value = self.editor.as_ref().map(|_| self.value.clone());
        let on_edit: TextChange = Rc::new(move |value, cx| {
            edit_state.update(cx, |s, cx| {
                s.show(0);
                cx.notify();
            });
            change(value, cx);
        });
        let forward = on_edit.clone();
        let input = TextField::new("entry", self.value, move |v, cx| forward(v, cx))
            .disabled(self.disabled)
            .label(self.label.clone())
            .when(can_clear, |f| {
                f.trailing(
                    IconButton::new("clear", strings.clear, Icon::Close).on_click(
                        move |_, w, cx| {
                            clear(String::new(), cx);
                            field_focus.focus(w, cx);
                            tracker.update(cx, |s, cx| {
                                s.show(0);
                                cx.notify()
                            });
                        },
                    ),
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
                    (frame, self.geometry),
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
        let selected = options
            .as_ref()
            .and_then(|(_, list, index)| list.source_index(*index).zip(list.get(*index).cloned()));
        let submit: WindowCallback = Rc::new(move |w, cx| {
            if let Some((i, text)) = &selected {
                pick(*i, text.to_string(), w, cx)
            }
        });
        let input = if options.is_some() {
            let submit = submit.clone();
            input.on_submit(move |_, w, cx| submit(w, cx))
        } else {
            input
        };
        let input = if let Some(build) = self.editor {
            let child = build(AutocompleteEditor {
                field: input,
                value: value.unwrap_or_default(),
                focus: focus.clone(),
                label: self.label,
                disabled: self.disabled,
                change: on_edit,
                submit,
            });
            if self.disabled {
                ui::inert(child).into_any_element()
            } else {
                child
            }
        } else {
            input.into_any_element()
        };
        let Some((_, options, _)) = options else {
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
        root.child(input).on_key_down(move |event, w, cx| {
            navigate(&state, event, &options, &self.rows, true, w, cx)
        })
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
    clear: Option<WindowCallback>,
    searchable: bool,
    change: Change<usize>,
    disabled: bool,
    menu: Option<MenuController>,
    geometry: PopupGeometry,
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
            clear: None,
            searchable: false,
            change: Rc::new(change),
            disabled: false,
            menu: None,
            geometry: Default::default(),
            focus: None,
        }
    }
    pub fn on_clear(mut self, clear: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.clear = Some(Rc::new(clear));
        self
    }
    pub fn menu_controller(mut self, controller: &MenuController) -> Self {
        self.menu = Some(controller.clone());
        self
    }
    pub fn menu_size(mut self, width: Option<f32>, max_height: f32) -> Self {
        self.geometry = PopupGeometry {
            width: width.map(|v| v.max(1.)),
            max_height: Some(max_height.max(1.)),
        };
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
impl RenderOnce for DropdownMenu {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let options = self.options.matching("", usize::MAX);
        let n = options.len();
        self.disabled |= self.rows.enabled(&options, 0, false).is_none();
        if let Some(clear) = self.clear.take()
            && self.selected.is_some()
            && !self.disabled
        {
            let label = MaterialStrings::current(w, cx).clear;
            return row()
                .id((self.id.clone(), "clearable"))
                .w_full()
                .child(div().flex_1().min_w_0().child(self))
                .child(
                    IconButton::new("clear", label, Icon::Close)
                        .on_click(move |_, w, cx| clear(w, cx)),
                )
                .into_any_element();
        }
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
        let disabled = self.disabled;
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
        bind_menu(self.menu, &focus, &state, (!disabled).then_some(index));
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
                (frame, self.geometry),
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
    (frame, geometry): (SurfaceFrame, PopupGeometry),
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
    let height = (height * n.min(VISIBLE_OPTIONS) as f32 + px(8.))
        .min(px(geometry.max_height.unwrap_or(f32::MAX)));
    let mut dropdown = ui::dropdown(height, panel.opacity(frame.progress));
    if let Some(width) = geometry.width {
        dropdown = dropdown.width(px(width))
    }
    frame.content(dropdown.on_dismiss(move |_, cx| {
        state.update(cx, |s, cx| {
            s.close();
            cx.notify()
        })
    }))
}
