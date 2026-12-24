use super::*;
use maui::{Bounds, MouseButton, Pixels, Point, canvas, fill, point, size};
use std::cell::{Cell, RefCell};

pub use maui::ui::ControlState as InteractionState;

const SPLASH_SECONDS: f32 = 0.32;
struct Splash {
    start: maui::Instant,
    origin: Point<Pixels>,
    owner: Option<maui::EntityId>,
    color: Hsla,
}
#[derive(Default)]
struct InkLayer {
    origin: Cell<Point<Pixels>>,
    splashes: RefCell<Vec<Splash>>,
}

/// The active ink features on one Material. Clones refer to the same surface.
#[derive(Clone, Default)]
pub struct MaterialInkController(Rc<InkLayer>);
impl PartialEq for MaterialInkController {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}
impl MaterialInkController {
    /// Stop every splash, including bounded effects in descendant controls.
    pub fn clear(&self, w: &mut Window) {
        self.0.splashes.borrow_mut().clear();
        w.refresh()
    }
    pub fn active_count(&self, cx: &App) -> usize {
        let now = cx.background_executor().now();
        self.0
            .splashes
            .borrow()
            .iter()
            .filter(|s| now.saturating_duration_since(s.start).as_secs_f32() < SPLASH_SECONDS)
            .count()
    }
    fn canvas(
        &self,
        owner: Option<maui::EntityId>,
        origin: Rc<InkLayer>,
    ) -> impl IntoElement + use<> {
        let layer = self.0.clone();
        canvas(
            move |bounds, _, _| origin.origin.set(bounds.origin),
            move |bounds, _, w, cx| {
                let now = cx.background_executor().now();
                let mut features = layer.splashes.borrow_mut();
                if features.is_empty() {
                    return;
                }
                features.retain(|s| {
                    now.saturating_duration_since(s.start).as_secs_f32() < SPLASH_SECONDS
                });
                for s in features.iter().filter(|s| s.owner == owner) {
                    let progress =
                        now.saturating_duration_since(s.start).as_secs_f32() / SPLASH_SECONDS;
                    let center = bounds.origin + s.origin;
                    let dx = s.origin.x.abs().max((bounds.size.width - s.origin.x).abs());
                    let dy = s
                        .origin
                        .y
                        .abs()
                        .max((bounds.size.height - s.origin.y).abs());
                    let radius =
                        px(f32::from(dx).hypot(f32::from(dy)) * (1. - (1. - progress).powi(3)));
                    let rect = Bounds::new(
                        center - point(radius, radius),
                        size(radius * 2., radius * 2.),
                    );
                    w.paint_quad(
                        fill(rect, s.color.opacity((1. - progress) * 0.19)).corner_radii(radius),
                    );
                    w.request_animation_frame();
                }
            },
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full()
    }
}
#[derive(Clone, PartialEq)]
struct Host {
    controller: MaterialInkController,
    color: Option<Hsla>,
}
/// A surface that owns ink effects. Unbounded responses spread beneath its
/// content. Ink wells, cards and opaque buttons clip to their own shapes.
#[derive(maui::IntoElement)]
pub struct Material {
    id: ElementId,
    surface: Surface,
    radius: f32,
    color: Option<Hsla>,
    controller: Option<MaterialInkController>,
}
impl ParentElement for Material {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.surface.extend(children)
    }
}
impl Material {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            surface: Surface::new(),
            radius: 0.,
            color: None,
            controller: None,
        }
    }
    pub fn colors(mut self, bg: Hsla, fg: Hsla) -> Self {
        self.surface = self.surface.colors(bg, fg);
        self
    }
    pub fn elevation(mut self, level: Elevation) -> Self {
        self.surface = self.surface.elevation(level);
        self
    }
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = value.max(0.);
        self
    }
    pub fn splash_color(mut self, color: Hsla) -> Self {
        self.color = Some(color);
        self
    }
    pub fn controller(mut self, controller: &MaterialInkController) -> Self {
        self.controller = Some(controller.clone());
        self
    }
}
impl RenderOnce for Material {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let controller = self.controller.unwrap_or_else(|| {
            w.use_keyed_state((self.id.clone(), "material-ink"), cx, |_, _| {
                MaterialInkController::default()
            })
            .read(cx)
            .clone()
        });
        if t.motion.is_disabled() || t.splash == SplashStyle::None {
            controller.0.splashes.borrow_mut().clear()
        }
        let children = std::mem::take(&mut self.surface.children);
        let base = self
            .surface
            .build(t)
            .id(self.id)
            .relative()
            .rounded(px(self.radius))
            .overflow_hidden()
            .child(controller.canvas(None, controller.0.clone()))
            .children(children);
        ui::scope(
            Host {
                controller,
                color: self.color,
            },
            base,
        )
    }
}

pub(crate) fn ink(
    el: Stateful<Div>,
    id: ElementId,
    color: Hsla,
    contained: bool,
    t: Theme,
    w: &mut Window,
    cx: &mut App,
) -> Stateful<Div> {
    if t.motion.is_disabled() || t.splash == SplashStyle::None {
        return el;
    }
    let local = w.use_keyed_state((id, "ink"), cx, |_, _| MaterialInkController::default());
    let host = w.inherited::<Host>();
    let controller = host
        .map(|h| &h.controller)
        .unwrap_or_else(|| local.read(cx))
        .clone();
    let color = host.and_then(|h| h.color).unwrap_or(color);
    let (owner, origin, el) = if contained || host.is_none() {
        let owner = Some(local.entity_id());
        let origin = local.read(cx).0.clone();
        let el = el
            .relative()
            .overflow_hidden()
            .child(controller.canvas(owner, origin.clone()));
        (owner, origin, el)
    } else {
        (None, controller.0.clone(), el)
    };
    el.on_mouse_down(MouseButton::Left, move |ev, w, cx| {
        controller.0.splashes.borrow_mut().push(Splash {
            start: cx.background_executor().now(),
            owner,
            origin: ev.position - origin.origin.get(),
            color,
        });
        w.refresh()
    })
}

/// Resolve a value using the current pointer, keyboard and selection state.
#[derive(Clone)]
pub struct WidgetStateProperty<T>(Rc<dyn Fn(WidgetState) -> T>);
impl<T: 'static> WidgetStateProperty<T> {
    pub fn resolve_with(resolve: impl Fn(WidgetState) -> T + 'static) -> Self {
        Self(Rc::new(resolve))
    }
    pub fn all(value: T) -> Self
    where
        T: Clone,
    {
        Self::resolve_with(move |_| value.clone())
    }
    pub fn resolve(&self, state: WidgetState) -> T {
        (self.0)(state)
    }
}

impl WidgetStateProperty<(Hsla, Hsla)> {
    /// Resolve (container, foreground) for controls throughout a subtree.
    /// Local button and ink overrides take precedence over the scope.
    pub fn scope(self, child: impl IntoElement) -> ui::Scope {
        ui::scope(
            ui::ControlStyle::new(move |state, w, cx| {
                let (bg, fg) = self.resolve(state);
                let theme = Theme::base(w, cx);
                let fg = if theme.high_contrast || w.system_preferences().high_contrast {
                    theme.contrasting_foreground(fg, bg)
                } else {
                    fg
                };
                maui::StyleRefinement::default().bg(bg).text_color(fg)
            }),
            child,
        )
    }
}

#[derive(Clone, Copy)]
pub struct StateLayer {
    foreground: Hsla,
    background: Hsla,
}
impl StateLayer {
    pub fn new(foreground: Hsla, background: Hsla) -> Self {
        Self {
            foreground,
            background,
        }
    }
    pub fn apply(self, el: Stateful<Div>, disabled: bool, t: Theme) -> Stateful<Div> {
        let Self {
            foreground: ink,
            background,
        } = self;
        let ink = t.foreground_on(ink, background);
        let overlay = move |amount| {
            let bg = background.blend(ink.opacity(amount));
            (bg, t.foreground_on(ink, bg))
        };
        let state_layer = move |s: maui::StyleRefinement, (bg, fg)| {
            let s = s.bg(bg);
            if t.high_contrast { s.text_color(fg) } else { s }
        };
        let focus = t.foreground_on(t.colors.focus_on(background), background);
        let hover = overlay(t.hover_opacity);
        let pressed = overlay(t.pressed_opacity);
        el.control_style(true)
            .bg(background)
            .text_color(ink)
            .border_2()
            .border_color(maui::transparent_black())
            .when(disabled, |el| {
                el.opacity(if t.high_contrast { 0.82 } else { 0.38 })
            })
            .when(!disabled, |el| {
                el.hover(move |s| state_layer(s, hover))
                    .active(move |s| state_layer(s, pressed))
                    .focus_visible(move |s| s.border_color(focus))
            })
    }
}

#[derive(maui::IntoElement)]
pub struct InkResponse {
    id: ElementId,
    label: SharedString,
    children: Vec<AnyElement>,
    radius: Option<f32>,
    contained: Option<bool>,
    action: Option<Action>,
    double: Option<Action>,
    secondary: Option<Action>,
    long_press: Option<Dismiss>,
    selected: Option<bool>,
    disabled: bool,
    colors: Option<WidgetStateProperty<(Hsla, Hsla)>>,
    error: bool,
}
parent!(InkResponse);
impl InkResponse {
    /// A circular response by default. Use InkWell for rectangular surfaces.
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            children: vec![],
            radius: None,
            contained: None,
            action: None,
            double: None,
            secondary: None,
            long_press: None,
            selected: None,
            disabled: false,
            colors: None,
            error: false,
        }
    }
    /// Limit the ripple to the control. Without a Material ancestor
    /// the response always provides its own bounded layer.
    pub fn contained(mut self, value: bool) -> Self {
        self.contained = Some(value);
        self
    }
    pub fn radius(mut self, value: f32) -> Self {
        self.radius = Some(value.max(0.));
        self
    }
    pub fn colors(mut self, colors: WidgetStateProperty<(Hsla, Hsla)>) -> Self {
        self.colors = Some(colors);
        self
    }
    pub fn error(mut self, error: bool) -> Self {
        self.error = error;
        self
    }
    pub fn selected(mut self, selected: bool) -> Self {
        self.selected = Some(selected);
        self
    }
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
    pub fn on_click(
        mut self,
        action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.action = Some(Box::new(action));
        self
    }
    pub fn on_double_click(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.double = Some(Box::new(f));
        self
    }
    pub fn on_secondary_click(
        mut self,
        f: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.secondary = Some(Box::new(f));
        self
    }
    pub fn on_long_press(mut self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        self.long_press = Some(Box::new(action));
        self
    }

    pub(crate) fn build(self, w: &mut Window, cx: &mut App, base: (Hsla, Hsla)) -> Stateful<Div> {
        let t = Theme::current(w, cx);
        let disabled = self.disabled
            || (self.action.is_none()
                && self.long_press.is_none()
                && self.double.is_none()
                && self.secondary.is_none());
        let state = WidgetState {
            input: w.control_state(self.id.clone()),
            disabled,
            selected: self.selected == Some(true),
            error: self.error,
        };
        let inherit = self.colors.is_none();
        let (bg, fg) = self.colors.map_or_else(
            || {
                if self.selected.is_none() {
                    return base;
                }
                let active =
                    t.motion
                        .state((self.id.clone(), "ink-selection"), state.selected, w, cx);
                (
                    mix_color(base.0, t.colors.secondary_container, active),
                    mix_color(base.1, t.colors.on_secondary_container, active),
                )
            },
            |p| p.resolve(state),
        );
        let long = self
            .long_press
            .map(Rc::<dyn Fn(&mut Window, &mut App)>::from);
        let alternate = long.clone();
        let el = ui::pressable(
            self.id.clone(),
            Role::Button,
            self.label,
            disabled,
            move |e, w, cx| {
                if e.click_count() == 2
                    && let Some(double) = &self.double
                {
                    double(e, w, cx)
                } else if let Some(action) = &self.action {
                    action(e, w, cx)
                } else if let Some(ref callback) = alternate {
                    callback(w, cx)
                }
            },
        )
        .relative()
        .when_some(self.selected, |el, selected| el.aria_selected(selected))
        .when(!disabled, |el| {
            el.when_some(self.secondary, |el, action| {
                el.on_aux_click(move |e, w, cx| {
                    if e.is_secondary() {
                        action(e, w, cx)
                    }
                })
            })
            .when_some(long, |el, callback| {
                el.child(ui::long_press_region(move |w, cx| callback(w, cx)))
            })
        })
        .children(self.children);
        let el = target(el, fg, bg, disabled, t)
            .aria_invalid(self.error)
            .control_style(inherit);
        let el = if let Some(radius) = self.radius {
            el.rounded(px(radius))
        } else {
            el.rounded_full()
        };
        if disabled {
            el
        } else {
            ink(
                el,
                self.id,
                fg,
                self.contained.unwrap_or(self.radius.is_some()),
                t,
                w,
                cx,
            )
        }
    }
}
impl RenderOnce for InkResponse {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let c = Theme::current(w, cx).colors;
        self.build(w, cx, (maui::transparent_black(), c.on_surface))
    }
}

#[derive(maui::IntoElement)]
pub struct InkWell(InkResponse);
impl ParentElement for InkWell {
    fn extend(&mut self, children: impl IntoIterator<Item = AnyElement>) {
        self.0.extend(children)
    }
}
impl InkWell {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self(InkResponse::new(id, label).radius(0.))
    }
    pub fn radius(self, value: f32) -> Self {
        Self(self.0.radius(value))
    }
    pub fn colors(self, colors: WidgetStateProperty<(Hsla, Hsla)>) -> Self {
        Self(self.0.colors(colors))
    }
    pub fn error(self, value: bool) -> Self {
        Self(self.0.error(value))
    }
    pub fn disabled(self, disabled: bool) -> Self {
        Self(self.0.disabled(disabled))
    }
    pub fn selected(self, value: bool) -> Self {
        Self(self.0.selected(value))
    }
    pub fn on_click(self, action: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_click(action))
    }
    pub fn on_long_press(self, action: impl Fn(&mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_long_press(action))
    }
}
impl RenderOnce for InkWell {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        self.0
    }
}
