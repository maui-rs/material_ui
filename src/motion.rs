use super::*;
use maui::{AnimationExt, SpringAnimation, SpringConfig};

/// Material motion separates geometry (which may overshoot) and visual effects.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MotionScheme {
    pub fast_spatial: SpringConfig,
    pub spatial: SpringConfig,
    pub slow_spatial: SpringConfig,
    pub fast_effects: SpringConfig,
    pub effects: SpringConfig,
    pub slow_effects: SpringConfig,
    pub reduced: bool,
}
impl MotionScheme {
    pub fn expressive() -> Self {
        let spring = |stiffness: f32, ratio: f32| {
            SpringConfig::new(stiffness, 2. * stiffness.sqrt() * ratio, 1.)
        };
        Self {
            fast_spatial: spring(800., 0.6),
            spatial: spring(380., 0.8),
            slow_spatial: spring(200., 0.8),
            fast_effects: spring(3800., 1.),
            effects: spring(1600., 1.),
            slow_effects: spring(800., 1.),
            reduced: false,
        }
    }
    pub fn standard() -> Self {
        let spring = |k: f32| SpringConfig::new(k, 1.8 * k.sqrt(), 1.);
        Self {
            fast_spatial: spring(1400.),
            spatial: spring(700.),
            slow_spatial: spring(300.),
            ..Self::expressive()
        }
    }
    pub fn disabled() -> Self {
        Self {
            reduced: true,
            ..Self::standard()
        }
    }
    pub fn is_disabled(self) -> bool {
        self.reduced
    }
    pub(crate) fn enter(self) -> SpringAnimation<f32> {
        SpringAnimation::new(self.effects)
            .to(1.)
            .from(if self.reduced { 1. } else { 0. })
    }
    pub(crate) fn sample(
        self,
        id: impl Into<ElementId>,
        target: f32,
        config: SpringConfig,
        w: &mut Window,
        cx: &App,
    ) -> f32 {
        ui::spring_value(id, target, (!self.reduced).then_some(config), w, cx)
    }
}

/// Fade in a replacement page. The outgoing page leaves the focus and
/// accessibility trees immediately. Re-rendering the same page does not restart it.
#[derive(maui::IntoElement)]
pub struct PageTransition {
    id: ElementId,
    page: ElementId,
    child: AnyElement,
}
impl PageTransition {
    pub fn new(
        id: impl Into<ElementId>,
        page: impl Into<ElementId>,
        child: impl IntoElement,
    ) -> Self {
        Self {
            id: id.into(),
            page: page.into(),
            child: child.into_any_element(),
        }
    }
}
impl RenderOnce for PageTransition {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        div()
            .id(self.id)
            .size_full()
            .child(div().size_full().child(self.child).with_spring(
                self.page,
                Theme::current(w, cx).motion.enter(),
                |el, p| el.opacity(p),
            ))
    }
}

/// Present a full-window route above the current view. A system back action
/// or Escape resolves the result with `None`. Return a value with `Response::finish`.
pub struct Navigator;
impl Navigator {
    pub fn push<T: 'static, E: IntoElement>(
        label: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> E + 'static,
    ) -> ui::Presentation<T> {
        let label = label.into();
        w.present_surface(cx, move |response, w, cx| {
            let t = Theme::current(w, cx);
            let rtl = w.system_preferences().right_to_left;
            let child = build(response.clone(), w, cx);
            let page = div()
                .size_full()
                .bg(t.colors.surface)
                .text_color(t.colors.on_surface)
                .child(child)
                .with_spring(
                    "route",
                    SpringAnimation::new(t.motion.spatial)
                        .to(1.)
                        .from(if t.motion.reduced { 1. } else { 0. }),
                    move |el, p: f32| {
                        el.relative()
                            .left(px((1. - p) * if rtl { -32. } else { 32. }))
                            .opacity(p.clamp(0., 1.))
                    },
                );
            ui::Modal::new("route", label.clone(), page, move |w, _| {
                response.dismiss(w);
            })
            .placement(ui::ModalPlacement::FullScreen)
            .dismiss_outside(false)
        })
    }
}
