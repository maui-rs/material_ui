use super::*;
use maui::SpringConfig;

/// How a surface enters and leaves. Travel is relative to the surface,
/// so the same transition works for a short sheet and a full-height drawer.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SurfaceTransition {
    Slide,
    Fade,
    /// Slide a fraction of the full distance while fading.
    FadeSlide {
        distance: f32,
    },
}

impl SurfaceTransition {
    pub(crate) fn travel(self, default: f32) -> f32 {
        match self {
            Self::Slide => default,
            Self::Fade => 0.,
            Self::FadeSlide { distance } => distance.clamp(0., 1.),
        }
    }
}

/// How the selected destination changes.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SelectionTransition {
    /// Move the indicator between measured destinations.
    Slide,
    /// Grow the new indicator in place while the old one shrinks.
    Scale,
    /// Cross-fade in place.
    Fade,
}

/// Material motion separates geometry (which may overshoot) and visual effects.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct MotionScheme {
    pub surface: SurfaceTransition,
    pub selection: SelectionTransition,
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
            surface: SurfaceTransition::Slide,
            selection: SelectionTransition::Slide,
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
            selection: SelectionTransition::Scale,
            fast_spatial: spring(1400.),
            spatial: spring(700.),
            slow_spatial: spring(300.),
            ..Self::expressive()
        }
    }
    /// Cross-fades for surfaces and selection without spatial travel.
    pub fn fade() -> Self {
        Self {
            surface: SurfaceTransition::Fade,
            selection: SelectionTransition::Fade,
            ..Self::standard()
        }
    }
    /// Override motion within a subtree. Reduced motion always takes precedence.
    pub fn scope(self, child: impl IntoElement) -> ui::Scope {
        ui::scope(self, child)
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
    pub(crate) fn resolve(self, local: Option<Self>) -> Self {
        if self.reduced {
            self
        } else {
            local.unwrap_or(self)
        }
    }
    pub(crate) fn spring(self, spring: SpringConfig) -> Option<SpringConfig> {
        (!self.reduced).then_some(spring)
    }
    pub(crate) fn entry(self) -> Option<SpringConfig> {
        self.spring(match self.surface {
            SurfaceTransition::Fade => self.slow_effects,
            _ => self.slow_spatial,
        })
    }
    pub(crate) fn present<T>(
        self,
        response: &ui::Response<T>,
        w: &Window,
        cx: &App,
    ) -> SurfaceFrame {
        let progress = response.transition(self.entry(), self.spring(self.spatial), w, cx);
        SurfaceFrame {
            progress,
            exiting: response.is_closing(),
        }
    }
    /// Shorter travel and faster settling for compact transient surfaces.
    pub(crate) fn transient<T>(
        self,
        response: &ui::Response<T>,
        w: &Window,
        cx: &App,
    ) -> SurfaceFrame {
        SurfaceFrame {
            progress: response.transition(
                self.spring(self.spatial),
                self.spring(self.slow_effects),
                w,
                cx,
            ),
            exiting: response.is_closing(),
        }
    }
    pub(crate) fn state(
        self,
        id: impl Into<ElementId>,
        active: bool,
        w: &mut Window,
        cx: &App,
    ) -> f32 {
        self.sample(id, u8::from(active) as f32, self.slow_effects, w, cx)
            .clamp(0., 1.)
    }
    /// Keep the last visible panel data only until the closing spring settles.
    /// Opening again mid-exit reverses the same track.
    pub(crate) fn popup<T: Clone + 'static>(
        self,
        key: impl Into<ElementId>,
        content: Option<T>,
        w: &mut Window,
        cx: &App,
    ) -> Option<(SurfaceFrame, T)> {
        w.with_global_id(key.into(), |id, w| {
            w.with_element_state_mut(id, |slot, w| {
                let (track, previous) =
                    slot.get_or_insert_with(|| (ui::SpringTrack::new(0.), None));
                let exiting = content.is_none();
                if !exiting {
                    *previous = content;
                }
                let data = previous.as_ref()?;
                let progress = track
                    .sample(
                        if exiting { 0. } else { 1. },
                        self.spring(self.slow_effects),
                        w,
                        cx,
                    )
                    .clamp(0., 1.);
                if exiting && progress == 0. {
                    *previous = None;
                    track.set(0., 0.);
                    return None;
                }
                Some((SurfaceFrame { progress, exiting }, data.clone()))
            })
        })
    }
    pub(crate) fn sample(
        self,
        id: impl Into<ElementId>,
        target: f32,
        config: SpringConfig,
        w: &mut Window,
        cx: &App,
    ) -> f32 {
        ui::spring_value(id, target, self.spring(config), w, cx)
    }
}

#[derive(Clone, Copy)]
pub(crate) struct SurfaceFrame {
    pub progress: f32,
    pub exiting: bool,
}
impl SurfaceFrame {
    pub fn content(self, child: impl IntoElement) -> AnyElement {
        if self.exiting {
            ui::inert(child).into_any_element()
        } else {
            child.into_any_element()
        }
    }

    pub fn floating(self, modal: ui::Modal, motion: MotionScheme, travel: f32) -> ui::Modal {
        let p = self.progress.clamp(0., 1.);
        modal
            .panel_transform(maui::point(0., motion.surface.travel(travel) * (1. - p)), p)
            .exiting(self.exiting)
    }
    pub fn apply(
        self,
        modal: ui::Modal,
        t: Theme,
        motion: MotionScheme,
        direction: maui::Point<f32>,
    ) -> ui::Modal {
        let p = self.progress.clamp(0., 1.);
        let alpha = if motion.surface == SurfaceTransition::Slide {
            1.
        } else {
            p
        };
        let distance = motion.surface.travel(1.) * (1. - p);
        modal
            .panel_transform(
                maui::point(direction.x * distance, direction.y * distance),
                alpha,
            )
            .scrim(t.colors.scrim.opacity(p))
            .exiting(self.exiting)
    }
}

/// Interpolate in RGB to avoid hue shifts through gray or transparent colors.
pub(crate) fn mix_color(from: Hsla, to: Hsla, phase: f32) -> Hsla {
    if phase <= 0. {
        return from;
    }
    if phase >= 1. {
        return to;
    }
    if from.a == 0. {
        return to.opacity(phase);
    }
    if to.a == 0. {
        return from.opacity(1. - phase);
    }
    maui::AnimationPhase(phase)
        .interpolate(maui::Rgba::from(from), maui::Rgba::from(to))
        .into()
}

fn page_travel(cx: &App) -> f32 {
    match cx.platform_info().os {
        maui::OperatingSystem::Ios => 0.24,
        _ => 0.08,
    }
}

/// Present a full-window route above the current view. A system back action
/// or Escape resolves the result with `None`. Return a value with `Response::finish`.
pub struct Navigator;
impl Navigator {
    pub fn depth(w: &Window) -> usize {
        w.route_depth()
    }
    pub fn pop(w: &mut Window) -> bool {
        w.dismiss_presented()
    }
    pub fn pop_to(w: &mut Window, depth: usize) {
        w.pop_routes_to(depth)
    }
    pub fn replace<T: 'static, E: IntoElement>(
        label: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> E + 'static,
    ) -> ui::Presentation<T> {
        if !w.try_pop_routes_to(w.route_depth().saturating_sub(1)) {
            return ui::Presentation::cancelled();
        }
        Self::push(label, w, cx, build)
    }
    pub fn push<T: 'static, E: IntoElement>(
        label: impl Into<SharedString>,
        w: &mut Window,
        cx: &mut App,
        build: impl Fn(ui::Response<T>, &mut Window, &mut App) -> E + 'static,
    ) -> ui::Presentation<T> {
        let label = label.into();
        w.push_route(cx, move |response, w, cx| {
            let t = Theme::current(w, cx);
            let direction = if w.system_preferences().right_to_left {
                -1.
            } else {
                1.
            };
            let frame = t.motion.transient(&response, w, cx);
            let travel = t.motion.surface.travel(page_travel(cx)) * direction;
            let page = div()
                .size_full()
                .bg(t.colors.surface)
                .text_color(t.colors.on_surface)
                .child(build(response.clone(), w, cx));
            ui::Modal::new("route", label.clone(), page, move |w, _| {
                response.dismiss(w);
            })
            .placement(ui::ModalPlacement::FullScreen)
            .panel_transform(
                maui::point(travel * (1. - frame.progress), 0.),
                frame.progress,
            )
            .exiting(frame.exiting)
            .dismiss_outside(false)
        })
    }
}

pub use maui::ui::RouteStack;
/// Retains the outgoing page factory until the transition completes.
#[derive(maui::IntoElement)]
pub struct PageTransition {
    id: ElementId,
    key: ElementId,
    build: PageFactory,
    travel: Option<f32>,
    motion: Option<MotionScheme>,
}
type PageFactory = Rc<dyn Fn(&mut Window, &mut App) -> AnyElement>;
struct PageLayers {
    current: (ElementId, PageFactory),
    previous: Option<(ElementId, PageFactory)>,
    track: ui::SpringTrack,
    direction: f32,
}
impl PageTransition {
    /// Keep both pages alive during a switch. Capture the destination key
    /// in the builder, so the old page can be rebuilt from live view state.
    pub fn new<V: 'static, E: IntoElement>(
        id: impl Into<ElementId>,
        key: impl Into<ElementId>,
        cx: &maui::Context<V>,
        build: impl Fn(&V, &maui::Context<V>) -> E + 'static,
    ) -> Self {
        let owner = cx.weak_entity();
        Self::builder(id, key, move |_, cx| {
            owner
                .update(cx, |view, cx| build(view, cx).into_any_element())
                .unwrap_or_else(|_| div().into_any_element())
        })
    }
    /// Build pages with direct access to the window and application.
    pub fn builder<E: IntoElement>(
        id: impl Into<ElementId>,
        key: impl Into<ElementId>,
        build: impl Fn(&mut Window, &mut App) -> E + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            key: key.into(),
            build: Rc::new(move |w, cx| build(w, cx).into_any_element()),
            travel: None,
            motion: None,
        }
    }
    pub fn motion(mut self, motion: MotionScheme) -> Self {
        self.motion = Some(motion);
        self
    }
    /// Fraction of the viewport to travel. Zero uses a cross-fade.
    pub fn travel(mut self, travel: f32) -> Self {
        self.travel = Some(travel.clamp(-1., 1.));
        self
    }
}
impl RenderOnce for PageTransition {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let motion = Theme::current(w, cx).motion.resolve(self.motion);
        let state = w.use_keyed_state((self.id.clone(), "layers"), cx, |_, _| PageLayers {
            current: (self.key.clone(), self.build.clone()),
            previous: None,
            track: ui::SpringTrack::new(1.),
            direction: 1.,
        });
        let (p, previous, direction) = state.update(cx, |s, cx| {
            if self.key != s.current.0 {
                let reverse = s.previous.as_ref().is_some_and(|v| v.0 == self.key);
                let initial = if reverse {
                    1. - s.track.sample(1., motion.spring(motion.spatial), w, cx)
                } else {
                    0.
                };
                s.previous = Some(s.current.clone());
                s.direction = if reverse { -s.direction } else { 1. };
                let velocity = if reverse {
                    -s.track.state().velocity
                } else {
                    0.
                };
                s.track.set(initial, velocity);
            }
            s.current = (self.key.clone(), self.build.clone());
            let p = s
                .track
                .sample(1., motion.spring(motion.spatial), w, cx)
                .clamp(0., 1.);
            if p >= 1. {
                s.previous = None
            }
            (p, s.previous.clone(), s.direction)
        });
        let distance = direction
            * motion
                .surface
                .travel(self.travel.unwrap_or_else(|| page_travel(cx)))
            * if w.system_preferences().right_to_left {
                -1.
            } else {
                1.
            };
        let mut root = div().id(self.id).relative().size_full().overflow_hidden();
        if let Some((id, old)) = previous {
            let old = w.with_id(id.clone(), |w| old(w, cx));
            root = root.child(div().id(id).absolute().size_full().opacity(1. - p).child(
                ui::inert(ui::translate(old, move |b| {
                    maui::point(b.size.width * (-distance * p), px(0.))
                })),
            ));
        }
        let current = w.with_id(self.key.clone(), |w| (self.build)(w, cx));
        root.child(
            div()
                .id(self.key)
                .size_full()
                .opacity(p)
                .child(ui::translate(current, move |b| {
                    maui::point(b.size.width * (distance * (1. - p)), px(0.))
                })),
        )
    }
}
