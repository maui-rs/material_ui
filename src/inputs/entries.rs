use super::*;
use std::future::Future;

/// Stable value and localized presentation. Equal labels are allowed.
#[derive(Clone)]
pub struct MenuEntry<T> {
    pub value: T,
    pub label: SharedString,
    pub disabled: bool,
    pub icon: Option<Icon>,
    view: Option<Rc<dyn Fn() -> AnyElement>>,
}
impl<T> MenuEntry<T> {
    pub fn new(value: T, label: impl Into<SharedString>) -> Self {
        Self {
            value,
            label: label.into(),
            disabled: false,
            icon: None,
            view: None,
        }
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn content<E: IntoElement>(mut self, build: impl Fn() -> E + 'static) -> Self {
        self.view = Some(Rc::new(move || build().into_any_element()));
        self
    }
}

#[derive(Clone, Default)]
pub(super) struct Rows(Rc<[Row]>);
struct Row {
    disabled: bool,
    icon: Option<Icon>,
    view: Option<Rc<dyn Fn() -> AnyElement>>,
}
impl Rows {
    fn from<T>(entries: &[MenuEntry<T>]) -> Self {
        Self(
            entries
                .iter()
                .map(|e| Row {
                    disabled: e.disabled,
                    icon: e.icon,
                    view: e.view.clone(),
                })
                .collect(),
        )
    }
    pub(super) fn disabled(&self, index: usize) -> bool {
        self.0.get(index).is_some_and(|r| r.disabled)
    }
    pub(super) fn enabled(
        &self,
        options: &ui::SuggestionMatches,
        index: usize,
        back: bool,
    ) -> Option<usize> {
        let n = options.len();
        (0..n)
            .map(|k| {
                if back {
                    (index + n - k) % n
                } else {
                    (index + k) % n
                }
            })
            .find(|i| options.source_index(*i).is_some_and(|j| !self.disabled(j)))
    }
    pub(super) fn render(&self, i: usize, label: &SharedString) -> AnyElement {
        let entry = self.0.get(i);
        if let Some(custom) = entry.and_then(|e| e.view.as_ref()) {
            return custom();
        }
        row()
            .flex_1()
            .min_w_0()
            .gap(px(8.))
            .children(entry.and_then(|e| e.icon))
            .child(div().flex_1().min_w_0().truncate().child(label.clone()))
            .into_any_element()
    }
}

impl DropdownMenu {
    pub fn entries<T: Clone + PartialEq + 'static>(
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        entries: impl IntoIterator<Item = MenuEntry<T>>,
        value: Option<T>,
        change: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        let entries: Vec<_> = entries.into_iter().collect();
        let selected = entries
            .iter()
            .position(|e| value.as_ref() == Some(&e.value));
        let labels = Suggestions::new(entries.iter().map(|e| e.label.clone()));
        let rows = Rows::from(&entries);
        let mut menu = Self::new(id, label, labels, selected, move |i, w, cx| {
            change(entries[i].value.clone(), w, cx)
        });
        menu.rows = rows;
        menu
    }
    pub fn searchable(mut self, value: bool) -> Self {
        self.searchable = value;
        self
    }
    pub(super) fn render_search(
        self,
        focus: FocusHandle,
        w: &mut Window,
        cx: &mut App,
    ) -> Autocomplete {
        let selected = self
            .selected
            .and_then(|i| self.options.matching("", usize::MAX).get(i).cloned())
            .unwrap_or_default();
        let state = w.use_keyed_state((self.id.clone(), "filter"), cx, |_, _| None::<String>);
        if !focus.is_focused(w) && state.read(cx).is_some() {
            state.update(cx, |s, _| *s = None);
        }
        let value = state
            .read(cx)
            .clone()
            .unwrap_or_else(|| selected.to_string());
        let edit = state.clone();
        let mut input = Autocomplete::new(self.id, value, self.options, move |text, cx| {
            edit.update(cx, |s, cx| {
                *s = Some(text);
                cx.notify()
            })
        })
        .label(self.label)
        .filter(state.read(cx).is_some() && focus.is_focused(w))
        .track_focus(&focus)
        .disabled(self.disabled);
        input.rows = self.rows;
        input.select = Some(Rc::new(move |i, w, cx| {
            state.update(cx, |s, cx| {
                *s = None;
                cx.notify()
            });
            (self.change)(i, w, cx)
        }));
        input
    }
}

impl Autocomplete {
    pub fn entries<T: Clone + 'static>(
        id: impl Into<ElementId>,
        query: impl Into<String>,
        entries: impl IntoIterator<Item = MenuEntry<T>>,
        edit: impl Fn(String, &mut App) + 'static,
        select: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> Self {
        let entries: Vec<_> = entries.into_iter().collect();
        let mut result = Self::new(
            id,
            query,
            Suggestions::new(entries.iter().map(|e| e.label.clone())),
            edit,
        );
        result.rows = Rows::from(&entries);
        result.select = Some(Rc::new(move |i, w, cx| {
            select(entries[i].value.clone(), w, cx)
        }));
        result
    }

    /// A new query cancels its predecessor, including the delayed continuation.
    pub fn remote<T: Clone + 'static, F: Future<Output = Vec<MenuEntry<T>>> + 'static>(
        id: impl Into<ElementId>,
        query: impl Into<String>,
        fetch: impl Fn(String) -> F + 'static,
        edit: impl Fn(String, &mut App) + 'static,
        select: impl Fn(T, &mut Window, &mut App) + 'static,
    ) -> RemoteAutocomplete<T> {
        RemoteAutocomplete {
            id: id.into(),
            query: query.into(),
            fetch: Box::new(move |q| Box::pin(fetch(q))),
            edit: Rc::new(edit),
            select: Rc::new(select),
            label: "".into(),
            delay: std::time::Duration::from_millis(180),
        }
    }
}
type Loader<T> = Box<dyn Fn(String) -> std::pin::Pin<Box<dyn Future<Output = Vec<MenuEntry<T>>>>>>;
struct Query<T> {
    text: Option<String>,
    rows: Vec<MenuEntry<T>>,
    task: Option<maui::Task<()>>,
}
#[derive(maui::IntoElement)]
pub struct RemoteAutocomplete<T: Clone + 'static> {
    id: ElementId,
    query: String,
    fetch: Loader<T>,
    edit: TextChange,
    select: Change<T>,
    label: SharedString,
    delay: std::time::Duration,
}
impl<T: Clone + 'static> RemoteAutocomplete<T> {
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = label.into();
        self
    }
    pub fn debounce(mut self, delay: std::time::Duration) -> Self {
        self.delay = delay;
        self
    }
}
impl<T: Clone + 'static> RenderOnce for RemoteAutocomplete<T> {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = w.use_keyed_state((self.id.clone(), "remote"), cx, |_, _| Query::<T> {
            text: None,
            rows: vec![],
            task: None,
        });
        let rows = state.update(cx, |s, cx| {
            if s.text.as_ref() != Some(&self.query) {
                s.rows.clear();
                let q = self.query.clone();
                s.text = Some(q.clone());
                s.task = Some(cx.spawn(async move |this, cx| {
                    cx.background_executor().timer(self.delay).await;
                    let rows = (self.fetch)(q.clone()).await;
                    let _ = this.update(cx, |s, cx| {
                        if s.text.as_ref() == Some(&q) {
                            s.rows = rows;
                            cx.notify()
                        }
                    });
                }));
            }
            s.rows.clone()
        });
        Autocomplete::entries(
            self.id,
            self.query,
            rows,
            move |v, cx| (self.edit)(v, cx),
            move |v, w, cx| (self.select)(v, w, cx),
        )
        .filter(false)
        .label(self.label)
    }
}

/// Anchored search suggestions with recent queries when the field is empty.
#[derive(maui::IntoElement)]
pub struct SearchAnchor {
    field: Autocomplete,
    history: Option<Suggestions>,
    full_screen: bool,
    empty: Option<SharedString>,
    select: Option<Change<SharedString>>,
}
impl SearchAnchor {
    pub fn new(
        id: impl Into<ElementId>,
        query: impl Into<String>,
        options: impl Into<Suggestions>,
        edit: impl Fn(String, &mut App) + 'static,
    ) -> Self {
        Self {
            field: Autocomplete::new(id, query, options, edit),
            history: None,
            full_screen: false,
            empty: None,
            select: None,
        }
    }
    /// Open a dedicated search route. Only a committed result changes the
    /// caller's query. Back and Escape leave the original value untouched.
    pub fn full_screen(mut self, enabled: bool) -> Self {
        self.full_screen = enabled;
        self
    }
    /// Message for a search page with no matches.
    pub fn empty_message(mut self, message: impl Into<SharedString>) -> Self {
        self.empty = Some(message.into());
        self
    }
    pub fn history(mut self, history: impl Into<Suggestions>) -> Self {
        self.history = Some(history.into());
        self
    }
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.field = self.field.label(label);
        self
    }
    pub fn on_select(
        mut self,
        select: impl Fn(SharedString, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.select = Some(Rc::new(select));
        self
    }
    /// Present the search view programmatically and await a result, if needed.
    pub fn open(&self, w: &mut Window, cx: &mut App) -> ui::Presentation<SharedString> {
        let label = self.field.label.clone();
        let initial = self.field.value.clone();
        let source = self.field.options.clone();
        let history = self.history.clone();
        let edit = self.field.change.clone();
        let choose = self.select.clone();
        let empty = self.empty.clone();
        Navigator::push(label.clone(), w, cx, move |response, w, cx| {
            let t = Theme::current(w, cx);
            let strings = *MaterialStrings::current(w, cx);
            let draft = w.use_keyed_state("query", cx, |_, _| initial.clone());
            let focus = w
                .use_keyed_state("search-focus", cx, |_, cx| {
                    cx.focus_handle().tab_stop(true).tab_index(-1)
                })
                .read(cx)
                .clone();
            let matches = w.use_keyed_state("search-results", cx, |_, _| {
                let mut s = ui::ListBoxState::default();
                s.show(0);
                s
            });
            let query = draft.read(cx).clone();
            let data = history
                .as_ref()
                .filter(|_| query.is_empty())
                .unwrap_or(&source);
            let options = matches.update(cx, |s, cx| s.options(data, &query, usize::MAX, cx));
            let index = matches.read(cx).highlighted().unwrap_or(0);
            let commit: Change<SharedString> = {
                let edit = edit.clone();
                let choose = choose.clone();
                let response = response.clone();
                Rc::new(move |text, w, cx| {
                    if response.finish(text.clone(), w) {
                        edit(text.to_string(), cx);
                        if let Some(choose) = &choose {
                            choose(text, w, cx);
                        }
                    }
                })
            };
            let change: TextChange = {
                let matches = matches.clone();
                Rc::new(move |text, cx| {
                    matches.update(cx, |s, _| s.show(0));
                    draft.update(cx, |q, cx| {
                        *q = text;
                        cx.notify()
                    });
                })
            };
            let clear = change.clone();
            let current = options.as_ref().and_then(|o| o.get(index)).cloned();
            let submit = commit.clone();
            let clear_focus = focus.clone();
            let input = TextField::new("input", query.clone(), move |value, cx| change(value, cx))
                .configuration(TextInputConfiguration {
                    input_action: TextInputAction::Search,
                    ..Default::default()
                })
                .style(FieldStyle::Search)
                .track_focus(&focus)
                .label(label.clone())
                .placeholder(label.to_string())
                .leading(
                    IconButton::new(
                        "back",
                        strings.close,
                        if w.system_preferences().right_to_left {
                            Icon::Next
                        } else {
                            Icon::Back
                        },
                    )
                    .on_click(move |_, w, _| {
                        response.dismiss(w);
                    }),
                )
                .when(!query.is_empty(), |field| {
                    field.trailing(
                        IconButton::new("clear", strings.clear, Icon::Close).on_click(
                            move |_, w, cx| {
                                clear(String::new(), cx);
                                clear_focus.focus(w, cx)
                            },
                        ),
                    )
                })
                .on_submit(move |text, w, cx| {
                    if let Some(value) = current
                        .clone()
                        .or_else(|| (!text.trim().is_empty()).then(|| text.to_owned().into()))
                    {
                        submit(value, w, cx)
                    }
                });
            let mut content = column()
                .id("search-view")
                .size_full()
                .p(px(8.))
                .gap(px(8.))
                .child(input);
            if let Some(options) = options {
                if options.is_empty() {
                    content = content.when_some(empty.clone(), |el, message| {
                        el.child(
                            div()
                                .id("empty")
                                .role(Role::Status)
                                .aria_label(message.clone())
                                .p(px(16.))
                                .child(message),
                        )
                    });
                } else {
                    let list = option_list(
                        (Rows::default(), options.clone()),
                        index,
                        &matches,
                        cx,
                        t,
                        move |_, text, w, cx| commit(text.clone(), w, cx),
                    );
                    content = content
                        .child(
                            div()
                                .id("results")
                                .role(Role::ListBox)
                                .aria_label(label.clone())
                                .flex_1()
                                .min_h_0()
                                .child(list),
                        )
                        .capture_key_down(move |e, w, cx| {
                            if e.keystroke.key != "escape" && focus.is_focused(w) {
                                navigate(&matches, e, &options, &Rows::default(), true, w, cx)
                            }
                        });
                }
            }
            Scaffold::new().child(content)
        })
    }
}
impl RenderOnce for SearchAnchor {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.full_screen {
            let t = Theme::current(w, cx);
            let text = if self.field.value.is_empty() {
                self.field.label.clone()
            } else {
                self.field.value.clone().into()
            };
            return target(
                ui::pressable(
                    self.field.id.clone(),
                    Role::Button,
                    self.field.label.clone(),
                    false,
                    move |_, w, cx| self.open(w, cx).detach(),
                ),
                t.colors.on_surface,
                t.colors.surface_container_high,
                false,
                t,
            )
            .flex()
            .w_full()
            .min_h(px(56.))
            .items_center()
            .px(px(16.))
            .gap(px(12.))
            .rounded_full()
            .child(Icon::Search)
            .child(div().min_w_0().truncate().child(text))
            .into_any_element();
        }
        self.field.search = true;
        if self.field.value.is_empty()
            && let Some(recent) = self.history
        {
            self.field.options = recent;
        }
        if let Some(select) = self.select {
            let current = self.field.options.clone();
            self.field.select = Some(Rc::new(move |i, w, cx| {
                if let Some(text) = current.matching("", usize::MAX).get(i) {
                    select(text.clone(), w, cx)
                }
            }));
        }
        self.field.into_any_element()
    }
}
