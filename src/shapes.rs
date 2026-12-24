//! Material shape library. Geometry is normalized once per shape. A compact
//! enum keeps icon-sized elements cheap to copy even in long virtual lists.
use super::*;
use maui::{
    Animation, AnimationExt, PathBuilder, canvas,
    ui::{Contour, ContourMorph},
};
use std::{
    f32::consts::{FRAC_PI_2, TAU},
    sync::OnceLock,
    time::Duration,
};

macro_rules! shapes {
    ($($name:ident),+ $(,)?) => {
        #[derive(Clone,Copy,Debug,PartialEq,Eq,Hash)]
        pub enum Shape { $($name),+ }
        impl Shape { pub const ALL:&[Self]=&[$(Self::$name),+]; }
    }
}
shapes! {
    Circle,Square,Slanted,Arch,Fan,Arrow,SemiCircle,Oval,Pill,Triangle,Diamond,ClamShell,
    Pentagon,Gem,Sunny,VerySunny,Cookie4Sided,Cookie6Sided,Cookie7Sided,Cookie9Sided,
    Cookie12Sided,Ghostish,Clover4Leaf,Clover8Leaf,Burst,SoftBurst,Boom,SoftBoom,Flower,
    Puffy,PuffyDiamond,PixelCircle,PixelTriangle,Bun,Heart
}

mod data;

impl Shape {
    pub fn contour(self) -> &'static Contour {
        static CACHE: [OnceLock<Contour>; Shape::ALL.len()] =
            [const { OnceLock::new() }; Shape::ALL.len()];
        CACHE[self as usize].get_or_init(|| self.build())
    }
    fn segments(self) -> impl Iterator<Item = [[f32; 2]; 3]> {
        self.cubics().iter().map(|row| {
            let [a, b, c, d, x, y] = row.map(|v| f32::from(v) / f32::from(u16::MAX));
            [[a, b], [c, d], [x, y]]
        })
    }
    fn start(self) -> [f32; 2] {
        let [_, _, _, _, x, y] = *self.cubics().last().unwrap();
        [x, y].map(|v| f32::from(v) / f32::from(u16::MAX))
    }
    fn build(self) -> Contour {
        Contour::from_cubics(self.start(), self.segments()).expect("closed Material shape")
    }
    /// Draw the original cubic curves directly. Flattening is only necessary for morphs.
    pub fn draw(self, diameter: f32, color: impl Into<Hsla>) -> impl IntoElement {
        let color = color.into();
        canvas(
            |_, _, _| (),
            move |b, _, w, _| {
                let mut path = PathBuilder::fill();
                let side = b.size.width.min(b.size.height);
                let map =
                    |[x, y]: [f32; 2]| b.center() + maui::point(side * (x - 0.5), side * (y - 0.5));
                path.move_to(map(self.start()));
                for [ctrl1, ctrl2, end] in self.segments() {
                    path.cubic_bezier_to(map(end), map(ctrl1), map(ctrl2));
                }
                path.close();
                if let Ok(p) = path.build() {
                    w.paint_path(p, color)
                }
            },
        )
        .size(px(diameter))
    }
}

/// A loading shape sequence. Precompute custom sequences outside render.
#[derive(Clone)]
pub struct ShapeSequence(std::sync::Arc<[ContourMorph]>, usize);
impl ShapeSequence {
    pub fn new(shapes: &[Shape]) -> Option<Self> {
        if shapes.len() < 2 {
            return None;
        }
        let transitions = shapes
            .windows(2)
            .map(|s| s[0].contour().morph_to(s[1].contour()));
        let last = shapes[shapes.len() - 1];
        let close = (last != shapes[0]).then(|| last.contour().morph_to(shapes[0].contour()));
        Some(Self(transitions.chain(close).collect(), shapes.len() - 1))
    }
    fn standard(determinate: bool) -> Self {
        use Shape::*;
        static LOOP: OnceLock<ShapeSequence> = OnceLock::new();
        static PULL: OnceLock<ShapeSequence> = OnceLock::new();
        if determinate {
            PULL.get_or_init(|| Self::new(&[Circle, SoftBurst]).unwrap())
        } else {
            LOOP.get_or_init(|| {
                Self::new(&[
                    SoftBurst,
                    Cookie9Sided,
                    Pentagon,
                    Pill,
                    Sunny,
                    Cookie4Sided,
                    Oval,
                    SoftBurst,
                ])
                .unwrap()
            })
        }
        .clone()
    }
}

/// A rotating shape for short waits, or a determinate pull gesture.
#[derive(maui::IntoElement)]
pub struct LoadingIndicator {
    id: ElementId,
    label: SharedString,
    value: Option<f32>,
    contained: bool,
    sequence: Option<ShapeSequence>,
    direct: bool,
}
impl LoadingIndicator {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            value: None,
            contained: false,
            sequence: None,
            direct: false,
        }
    }
    pub fn contained(mut self) -> Self {
        self.contained = true;
        self
    }
    pub fn progress(mut self, value: f32) -> Self {
        self.value = value.is_finite().then(|| value.clamp(0., 1.));
        self
    }
    pub(crate) fn drag_progress(mut self, value: f32) -> Self {
        self.direct = true;
        self.progress(value)
    }
    pub fn sequence(mut self, sequence: ShapeSequence) -> Self {
        self.sequence = Some(sequence);
        self
    }
}
impl RenderOnce for LoadingIndicator {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let color = t.loading.active.unwrap_or(if self.contained {
            c.on_primary_container
        } else {
            c.primary
        });
        let seq = self
            .sequence
            .unwrap_or_else(|| ShapeSequence::standard(self.value.is_some()));
        let animate = !t.motion.reduced && self.value.is_none();
        let progress = self.value.map(|value| {
            if self.direct {
                value
            } else {
                t.motion
                    .sample(
                        (self.id.clone(), "loading-progress"),
                        value,
                        t.motion.slow_effects,
                        w,
                        cx,
                    )
                    .clamp(0., 1.)
            }
        });
        // Quarter-turns and the background rotation must both close at the seam.
        let steps = if animate { 4 * seq.0.len() } else { seq.1 };
        let duration = Duration::from_millis(650 * steps as u64);
        let host = center()
            .id(self.id)
            .size(px(t.loading.size.unwrap_or(48.)))
            .flex_none()
            .role(Role::ProgressIndicator)
            .aria_label(self.label)
            .when(self.contained, |el| {
                el.bg(t.loading.container.unwrap_or(c.primary_container))
                    .rounded_full()
            })
            .when_some(self.value, |el, p| {
                el.aria_min_numeric_value(0.)
                    .aria_max_numeric_value(1.)
                    .aria_numeric_value(p as f64)
            });
        let draw = move |el: Div, p: f32| {
            let pos = p.clamp(0., 1.) * steps as f32;
            let step = (pos as usize).min(steps - 1);
            let fraction = pos - step as f32;
            let shape = seq.0[step % seq.0.len()].clone();
            let progress = if animate {
                t.motion
                    .spatial
                    .step(maui::SpringState::default(), 1., fraction * 0.65)
                    .position
            } else {
                fraction
            };
            let rotation = if animate {
                (step as f32 + progress) * FRAC_PI_2
                    + p * (duration.as_secs_f32() / 4.666).round() * TAU
            } else if t.motion.reduced {
                0.
            } else {
                p * FRAC_PI_2
            };
            el.child(
                canvas(
                    |_, _, _| (),
                    move |b, _, w, _| {
                        let mut path = PathBuilder::fill();
                        shape.append(&mut path, b, progress, rotation);
                        if let Ok(p) = path.build() {
                            w.paint_path(p, color)
                        }
                    },
                )
                .size_full(),
            )
        };
        let el = div().size(px(38.));
        if animate {
            host.child(
                el.with_animation("loading", Animation::new(duration).repeat(), draw)
                    .while_visible(),
            )
        } else {
            host.child(draw(el, progress.unwrap_or(0.)))
        }
    }
}
