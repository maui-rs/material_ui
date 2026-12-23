//! Form state belongs to the view, independent of the lifetime of its fields.
use super::*;
use maui::{Entity, FocusHandle, Subscription, Task, TextInputConfiguration};
use std::{collections::BTreeMap, future::Future, pin::Pin};

/// Immutable snapshot passed to validators and submit callbacks.
pub type FormValues = BTreeMap<SharedString, String>;
type Validator = Box<dyn Fn(&str, &FormValues) -> Option<SharedString>>;
type Completion = Pin<Box<dyn Future<Output = Result<(), SharedString>>>>;
type Submit = Rc<dyn Fn(FormValues, &mut Window, &mut App) -> Option<Completion>>;

/// A named field. Validation can inspect other fields without borrowing an editor.
pub struct FormField {
    name: SharedString,
    label: SharedString,
    initial: String,
    hint: Option<SharedString>,
    config: TextInputConfiguration,
    validate: Option<Validator>,
    error: Option<SharedString>,
    touched: bool,
    focus: Option<(FocusHandle, Subscription)>,
}
impl FormField {
    pub fn new(name: impl Into<SharedString>, label: impl Into<SharedString>) -> Self {
        Self {
            name: name.into(),
            label: label.into(),
            initial: String::new(),
            hint: None,
            config: Default::default(),
            validate: None,
            error: None,
            touched: false,
            focus: None,
        }
    }
    pub fn initial(mut self, value: impl Into<String>) -> Self {
        self.initial = value.into();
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
        self.validate = Some(Box::new(check));
        self
    }
}

/// Store one entity per form. A failed submit exposes all errors and moves
/// focus to the first invalid field in display order.
pub struct FormState {
    fields: Vec<FormField>,
    values: FormValues,
    submit: Option<Submit>,
    pending: Option<Task<()>>,
    failure: Option<SharedString>,
}
impl FormState {
    pub fn new(fields: impl IntoIterator<Item = FormField>) -> Self {
        let fields: Vec<_> = fields.into_iter().collect();
        let values: FormValues = fields
            .iter()
            .map(|f| (f.name.clone(), f.initial.clone()))
            .collect();
        assert_eq!(values.len(), fields.len(), "duplicate form field name");
        Self {
            fields,
            values,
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
            .any(|f| self.values[&f.name] != f.initial)
    }
    fn validate(&mut self, all: bool) {
        for field in &mut self.fields {
            field.touched |= all;
            if field.touched {
                field.error = field
                    .validate
                    .as_ref()
                    .and_then(|check| check(&self.values[&field.name], &self.values));
            }
        }
    }
    pub fn set(&mut self, name: &str, value: String, cx: &mut Context<Self>) -> bool {
        let Some(entry) = self.values.get_mut(name) else {
            return false;
        };
        if *entry != value {
            *entry = value;
            self.pending = None;
            self.failure = None;
            self.validate(false);
            cx.notify();
        }
        true
    }
    pub fn reset(&mut self, cx: &mut Context<Self>) {
        self.pending = None;
        self.failure = None;
        for f in &mut self.fields {
            self.values.insert(f.name.clone(), f.initial.clone());
            f.touched = false;
            f.error = None;
        }
        cx.notify();
    }
    /// Returns false on a validation error or when already submitting.
    pub fn submit(form: &Entity<Self>, w: &mut Window, cx: &mut App) -> bool {
        let Some((handler, values)) = form.update(cx, |s, cx| {
            if s.is_submitting() {
                return None;
            }
            s.validate(true);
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
                        state.validate(false);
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
