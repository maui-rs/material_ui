//! Form state belongs to the view, independent of the lifetime of its fields.
use super::*;
use maui::{Entity, FocusHandle, Subscription, Task, TextInputConfiguration};
use std::{collections::BTreeMap, future::Future, pin::Pin};

/// Immutable snapshot passed to validators and submit callbacks.
#[derive(Clone, Default)]
pub struct FormValues(BTreeMap<SharedString, Value>);
type Value = Rc<dyn std::any::Any>;
impl FormValues {
    /// Read the original value without converting dates or selections to text.
    pub fn get<T: 'static>(&self, name: &str) -> Option<&T> {
        self.0.get(name)?.downcast_ref()
    }
}
impl std::ops::Index<&str> for FormValues {
    type Output = String;
    fn index(&self, name: &str) -> &String {
        self.get(name).expect("unknown or non-text form field")
    }
}
/// When validation errors are refreshed without submitting the form.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum AutovalidateMode {
    Disabled,
    #[default]
    OnBlur,
    OnInteraction,
    Always,
}
type Validator = Box<dyn Fn(&FormValues) -> Option<SharedString>>;
type FieldBuilder = Box<dyn Fn(&FormValues, &Entity<FormState>, &FormField) -> AnyElement>;

pub type FieldChange<T> = Box<dyn Fn(T, &mut Window, &mut App)>;

/// A typed field's current value, focus target and write callback.
pub struct FieldBinding<T> {
    pub value: T,
    pub label: SharedString,
    pub error: Option<SharedString>,
    pub focus: FocusHandle,
    pub change: FieldChange<T>,
}

pub struct TypedFormField<T>(FormField, std::marker::PhantomData<T>);
impl<T: 'static> TypedFormField<T> {
    pub fn validate(
        mut self,
        check: impl Fn(&T, &FormValues) -> Option<SharedString> + 'static,
    ) -> Self {
        let key = self.0.name.clone();
        self.0.validate = Some(Box::new(move |all| check(all.get(&key).unwrap(), all)));
        self
    }
}
impl<T> From<TypedFormField<T>> for FormField {
    fn from(value: TypedFormField<T>) -> Self {
        value.0
    }
}
type Completion = Pin<Box<dyn Future<Output = Result<(), SharedString>>>>;
type Submit = Rc<dyn Fn(FormValues, &mut Window, &mut App) -> Option<Completion>>;

/// A named field. Validation can inspect other fields without borrowing an editor.
pub struct FormField {
    name: SharedString,
    label: SharedString,
    initial: Value,
    equal: fn(&Value, &Value) -> bool,
    build: Option<FieldBuilder>,
    hint: Option<SharedString>,
    config: TextInputConfiguration,
    configure: Option<Box<dyn Fn(TextField) -> TextField>>,
    validate: Option<Validator>,
    error: Option<SharedString>,
    touched: bool,
    focus: Option<(FocusHandle, Subscription)>,
}
impl FormField {
    /// Build a controlled field of any type. Convert with .into() for mixed forms.
    pub fn typed<T: Clone + PartialEq + 'static, E: IntoElement>(
        name: impl Into<SharedString>,
        label: impl Into<SharedString>,
        initial: T,
        render: impl Fn(FieldBinding<T>) -> E + 'static,
    ) -> TypedFormField<T> {
        let mut field = Self::new(name, label);
        field.initial = Rc::new(initial);
        field.equal = |a, b| a.downcast_ref::<T>() == b.downcast_ref::<T>();
        field.build = Some(Box::new(move |all, owner, f| {
            let name = f.name.clone();
            let owner = owner.clone();
            render(FieldBinding {
                value: all.get::<T>(&name).unwrap().clone(),
                label: f.label.clone(),
                error: f.error.clone(),
                focus: f.focus.as_ref().unwrap().0.clone(),
                change: Box::new(move |value, _, cx| {
                    owner.update(cx, |s, cx| s.set_value(&name, value, cx));
                }),
            })
            .into_any_element()
        }));
        TypedFormField(field, std::marker::PhantomData)
    }
    pub fn new(name: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            initial: Rc::new(String::new()),
            equal: |a, b| a.downcast_ref::<String>() == b.downcast_ref::<String>(),
            build: None,
            hint: None,
            config: Default::default(),
            configure: None,
            validate: None,
            error: None,
            touched: false,
            focus: None,
        }
    }
    /// Apply the same editor configuration as a standalone TextField.
    pub fn text_field(mut self, build: impl Fn(TextField) -> TextField + 'static) -> Self {
        assert!(self.build.is_none(), "expected a text field");
        self.configure = Some(Box::new(build));
        self
    }
    pub fn dropdown<T: Clone + PartialEq + 'static>(
        name: impl Into<SharedString>,
        label: impl Into<SharedString>,
        initial: Option<T>,
        entries: Vec<MenuEntry<T>>,
    ) -> TypedFormField<Option<T>> {
        let name = name.into();
        Self::typed(name.clone(), label, initial, move |field| {
            DropdownMenu::entries(
                name.clone(),
                field.label,
                entries.clone(),
                field.value,
                move |value, w, cx| (field.change)(Some(value), w, cx),
            )
            .track_focus(&field.focus)
        })
    }
    pub fn date(
        name: impl Into<SharedString>,
        label: impl Into<SharedString>,
        initial: Date,
        options: DatePickerOptions,
    ) -> TypedFormField<Date> {
        let name = name.into();
        Self::typed(name.clone(), label, initial, move |field| {
            let options = options.clone();
            let change = Rc::new(field.change);
            Button::new(name.clone(), format!("{} {}", field.label, field.value))
                .track_focus(&field.focus)
                .on_click(move |_, w, cx| {
                    let pick = DatePicker::show_with(
                        field.label.clone(),
                        field.value,
                        options.clone(),
                        w,
                        cx,
                    );
                    let change = change.clone();
                    w.spawn(cx, async move |cx| {
                        if let Some(day) = pick.await {
                            let _ = cx.update(|w, cx| change(day, w, cx));
                        }
                    })
                    .detach();
                })
        })
    }
    pub fn initial(mut self, value: impl Into<String>) -> Self {
        assert!(
            self.build.is_none(),
            "set typed initial values in FormField::typed"
        );
        self.initial = Rc::new(value.into());
        self
    }
    pub fn helper(mut self, value: impl Into<SharedString>) -> Self {
        self.hint = Some(value.into());
        self
    }
    pub fn configuration(mut self, value: TextInputConfiguration) -> Self {
        self.config = value;
        self
    }
    pub fn validate(
        mut self,
        check: impl Fn(&str, &FormValues) -> Option<SharedString> + 'static,
    ) -> Self {
        assert!(
            self.build.is_none(),
            "validate typed values before conversion to FormField"
        );
        let key = self.name.clone();
        self.validate = Some(Box::new(move |all| check(&all[&*key], all)));
        self
    }
}

/// Store one entity per form. A failed submit exposes all errors and moves
/// focus to the first invalid field in display order.
pub struct FormState {
    fields: Vec<FormField>,
    mode: AutovalidateMode,
    values: FormValues,
    submit: Option<Submit>,
    pending: Option<Task<()>>,
    failure: Option<SharedString>,
}
impl FormState {
    pub fn new(fields: impl IntoIterator<Item = FormField>) -> Self {
        let fields: Vec<_> = fields.into_iter().collect();
        let values: BTreeMap<_, _> = fields
            .iter()
            .map(|f| (f.name.clone(), f.initial.clone()))
            .collect();
        assert_eq!(values.len(), fields.len(), "duplicate form field name");
        Self {
            fields,
            mode: Default::default(),
            values: FormValues(values),
            submit: None,
            pending: None,
            failure: None,
        }
    }
    pub fn on_submit(
        mut self,
        submit: impl Fn(FormValues, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.submit = Some(Rc::new(move |v, w, cx| {
            submit(v, w, cx);
            None
        }));
        self
    }
    /// Keep a single submission in flight. A reset or a subsequent edit drops
    /// the pending completion, so its result cannot overwrite newer input.
    pub fn on_submit_async<F: Future<Output = Result<(), SharedString>> + 'static>(
        mut self,
        submit: impl Fn(FormValues) -> F + 'static,
    ) -> Self {
        self.submit = Some(Rc::new(move |v, _, _| Some(Box::pin(submit(v)))));
        self
    }
    pub fn values(&self) -> &FormValues {
        &self.values
    }
    pub fn error(&self, name: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|f| f.name.as_ref() == name)?
            .error
            .as_deref()
    }
    pub fn submission_error(&self) -> Option<&str> {
        self.failure.as_deref()
    }
    pub fn is_submitting(&self) -> bool {
        self.pending.is_some()
    }
    pub fn is_dirty(&self) -> bool {
        self.fields
            .iter()
            .any(|f| !(f.equal)(&self.values.0[&f.name], &f.initial))
    }
    pub fn autovalidate(mut self, mode: AutovalidateMode) -> Self {
        self.mode = mode;
        if mode == AutovalidateMode::Always {
            self.revalidate(true)
        }
        self
    }
    pub fn validate(&mut self, cx: &mut Context<Self>) -> bool {
        self.revalidate(true);
        cx.notify();
        self.fields.iter().all(|field| field.error.is_none())
    }
    pub fn validate_field(&mut self, name: &str, cx: &mut Context<Self>) -> bool {
        let Some(field) = self.fields.iter_mut().find(|f| f.name.as_ref() == name) else {
            return false;
        };
        field.touched = true;
        field.error = field
            .validate
            .as_ref()
            .and_then(|check| check(&self.values));
        cx.notify();
        field.error.is_none()
    }
    fn revalidate(&mut self, all: bool) {
        for field in &mut self.fields {
            field.touched |= all;
            if field.touched {
                field.error = field
                    .validate
                    .as_ref()
                    .and_then(|check| check(&self.values));
            }
        }
    }
    pub fn set(&mut self, name: &str, value: String, cx: &mut Context<Self>) -> bool {
        self.set_value(name, value, cx)
    }
    pub fn set_value<T: 'static>(&mut self, name: &str, value: T, cx: &mut Context<Self>) -> bool {
        let Some(entry) = self.values.0.get_mut(name) else {
            return false;
        };
        if !entry.is::<T>() {
            return false;
        }
        let field = self
            .fields
            .iter_mut()
            .find(|f| f.name.as_ref() == name)
            .unwrap();
        let value: Value = Rc::new(value);
        if !(field.equal)(entry, &value) {
            if self.mode == AutovalidateMode::OnInteraction
                || (self.mode == AutovalidateMode::OnBlur && field.build.is_some())
            {
                field.touched = true
            }
            *entry = value;
            self.pending = None;
            self.failure = None;
            if self.mode != AutovalidateMode::Disabled {
                self.revalidate(false);
            }
            cx.notify();
        }
        true
    }
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.failure = None;
        for f in &mut self.fields {
            self.values.0.insert(f.name.clone(), f.initial.clone());
            f.touched = false;
            f.error = None;
        }
        if self.mode == AutovalidateMode::Always {
            self.revalidate(true);
        }
        cx.notify();
    }
    /// Returns false on a validation error or when already submitting.
    pub fn submit(form: &Entity<Self>, w: &mut Window, cx: &mut App) -> bool {
        let Some((handler, values)) = form.update(cx, |s, cx| {
            if s.is_submitting() {
                return None;
            }
            s.revalidate(true);
            s.failure = None;
            cx.notify();
            if let Some(field) = s.fields.iter().find(|f| f.error.is_some()) {
                if let Some((focus, _)) = &field.focus {
                    focus.focus(w, cx)
                }
                return None;
            }
            Some((s.submit.clone(), s.values.clone()))
        }) else {
            return false;
        };
        if let Some(handler) = handler
            && let Some(result) = handler(values, w, cx)
        {
            form.update(cx, |s, cx| {
                s.pending = Some(cx.spawn(async move |weak, cx| {
                    let err = result.await.err();
                    let _ = weak.update(cx, |s, cx| {
                        s.failure = err;
                        s.pending = None;
                        cx.notify()
                    });
                }));
                cx.notify();
            });
        }
        true
    }
}

/// A column of Material fields bound to one form entity. Enter advances to
/// the next field, or submits from the last field.
#[derive(maui::IntoElement)]
pub struct Form {
    id: ElementId,
    state: Entity<FormState>,
    label: Option<SharedString>,
    button: Option<SharedString>,
    connected: bool,
}
impl Form {
    /// Share the outer corners of adjacent fields, with a narrow inner gap.
    pub fn connected(mut self) -> Self {
        self.connected = true;
        self
    }
    pub fn new(id: impl Into<ElementId>, state: &Entity<FormState>) -> Self {
        Self {
            id: id.into(),
            state: state.clone(),
            label: None,
            button: None,
            connected: false,
        }
    }
    /// Give the form an accessible name, especially when a page has several forms.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }
    pub fn submit_button(mut self, label: impl Into<SharedString>) -> Self {
        self.button = Some(label.into());
        self
    }
}
impl RenderOnce for Form {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = Theme::current(w, cx).colors.error;
        self.state.update(cx, |s, cx| {
            for (index, field) in s.fields.iter_mut().enumerate() {
                if field.focus.is_none() {
                    let focus = cx.focus_handle().tab_stop(true);
                    let sub = cx.on_blur(&focus, w, move |state, _, cx| {
                        state.fields[index].touched = true;
                        if state.mode != AutovalidateMode::Disabled {
                            state.revalidate(false);
                        }
                        cx.notify();
                    });
                    field.focus = Some((focus, sub));
                }
            }
        });
        let s = self.state.read(cx);
        let pending = s.is_submitting();
        let mut body = column()
            .id(self.id)
            .role(Role::Form)
            .when_some(self.label, |el, label| el.aria_label(label))
            .w_full()
            .gap(px(if self.connected { 2. } else { 12. }));
        for (i, f) in s.fields.iter().enumerate() {
            if let Some(build) = &f.build {
                body = body.child(build(&s.values, &self.state, f));
                if let Some(error) = &f.error {
                    body = body.child(
                        div()
                            .id((ElementId::from(f.name.clone()), "error"))
                            .role(Role::Alert)
                            .aria_label(error.clone())
                            .text_color(color)
                            .child(error.clone()),
                    );
                }
                continue;
            }
            let owner = self.state.clone();
            let name = f.name.clone();
            let submit = self.state.clone();
            let next = s
                .fields
                .get(i + 1)
                .and_then(|n| n.focus.as_ref())
                .map(|f| f.0.clone());
            let mut config = f.config.clone();
            if config.input_action == maui::TextInputAction::Unspecified {
                config.input_action = if next.is_some() {
                    maui::TextInputAction::Next
                } else {
                    maui::TextInputAction::Done
                };
            }
            let mut field =
                TextField::new(name.clone(), s.values[&name].clone(), move |value, cx| {
                    owner.update(cx, |s, cx| s.set(&name, value, cx));
                })
                .configuration(config)
                .label(f.label.clone())
                .track_focus(&f.focus.as_ref().unwrap().0)
                .on_submit(move |_, w, cx| {
                    if let Some(h) = &next {
                        h.focus(w, cx)
                    } else {
                        FormState::submit(&submit, w, cx);
                    }
                });
            if let Some(build) = &f.configure {
                field = build(field);
            }
            if self.connected && s.fields.len() > 1 {
                field = field.position(if i == 0 {
                    FieldPosition::First
                } else if i + 1 == s.fields.len() {
                    FieldPosition::Last
                } else {
                    FieldPosition::Middle
                });
            }
            if let Some(error) = &f.error {
                field = field.error(error.clone())
            } else if let Some(hint) = &f.hint {
                field = field.helper(hint.clone())
            }
            body = body.child(field);
        }
        body.when_some(s.failure.clone(), |el, msg| {
            el.child(
                div()
                    .id("submission-error")
                    .role(Role::Alert)
                    .aria_label(msg.clone())
                    .text_color(color)
                    .child(msg),
            )
        })
        .when_some(self.button, |el, label| {
            el.child(
                Button::new("submit", label)
                    .disabled(pending)
                    .on_click(move |_, w, cx| {
                        FormState::submit(&self.state, w, cx);
                    }),
            )
        })
    }
}
