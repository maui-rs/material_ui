use material_ui::*;
use maui::{Entity, Window, div, prelude::*, px};
// The CLI creates an application whose entry point refers to ui::Counter.
#[derive(Default)]
pub struct Counter {
    form: Option<Entity<FormState>>,
    level: f64,
    checked: bool,
    page: usize,
}
impl Render for Counter {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let form = self.form.get_or_insert_with(|| {
            cx.new(|_| {
                FormState::new([FormField::new("name", "Name")
                    .validate(|s, _| s.is_empty().then(|| "Required".into()))])
            })
        });
        Scaffold::new().child(
            div()
                .flex()
                .flex_col()
                .p(px(16.))
                .gap(px(8.))
                .child(
                    Form::new("form", form)
                        .label("Signup")
                        .submit_button("Join"),
                )
                .child(Checkbox::new(
                    "enabled",
                    "Enabled",
                    self.checked,
                    cx.processor(|s, v, _, cx| {
                        s.checked = v;
                        cx.notify()
                    }),
                ))
                .child(Checkbox::new("mixed", "Mixed", false, |_, _, _| {}).indeterminate())
                .child(Slider::new(
                    "level",
                    "Level",
                    ValueRange::new(0., 10.).step(1.),
                    self.level,
                    cx.processor(|s, v, _, cx| {
                        s.level = v;
                        cx.notify()
                    }),
                ))
                .child(div().w_full().h(px(130.)).child(Carousel::new(
                    "slides",
                    "Slides",
                    3,
                    self.page,
                    |i, _, _| format!("Slide {i}"),
                    cx.processor(|s, v, _, cx| {
                        s.page = v;
                        cx.notify()
                    }),
                ))),
        )
    }
}
