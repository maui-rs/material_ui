//! Material 3 Expressive components built from MAUI elements.
//!
//! State belongs to the calling view. Give each interactive component a stable
//! ID, update its value in the callback and notify the view. Installing a theme
//! is optional. The default follows each window's system appearance.
mod buttons;
mod chips;
mod feedback;
mod form;
mod gestures;
mod icons;
mod inputs;
mod localization;
mod motion;
mod overlays;
mod pickers;
mod scroll_field;
mod selection;
mod shapes;
mod surfaces;
mod theme;
mod toolbar;

pub use buttons::*;
pub use chips::*;
pub use feedback::*;
pub use form::*;
pub use gestures::*;
pub use icons::*;
pub use inputs::*;
pub use localization::*;
pub use maui::ui::{Selection, Suggestions, ValueRange};
pub use md_icons as symbols;
pub use motion::*;
pub use overlays::*;
pub use pickers::*;
pub use scroll_field::*;
pub use selection::*;
pub use shapes::*;
pub use surfaces::*;
pub use theme::*;
pub use toolbar::*;

use maui::{
    AnyElement, App, ClickEvent, Div, ElementId, FontWeight, Hsla, Role, SharedString, Stateful,
    Window, div, prelude::*, px, relative, ui,
};
use std::rc::Rc;

type Action = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;
type Change<T> = Rc<dyn Fn(T, &mut Window, &mut App)>;
type Dismiss = Box<dyn Fn(&mut Window, &mut App)>;
type WindowCallback = Rc<dyn Fn(&mut Window, &mut App)>;

fn row() -> Div {
    div().flex().items_center()
}
fn column() -> Div {
    div().flex().flex_col()
}
fn center() -> Div {
    row().justify_center()
}
fn target(
    el: Stateful<Div>,
    ink: Hsla,
    background: Hsla,
    disabled: bool,
    t: Theme,
) -> Stateful<Div> {
    el.bg(background)
        .text_color(ink)
        .border_2()
        .border_color(maui::transparent_black())
        .when(disabled, |el| el.opacity(0.38))
        .when(!disabled, |el| {
            el.hover(move |s| s.bg(background.blend(ink.opacity(t.hover_opacity))))
                .active(move |s| s.bg(background.blend(ink.opacity(t.pressed_opacity))))
                .focus_visible(move |s| s.border_color(t.colors.focus_on(background)))
        })
}

macro_rules! parent {
    ($name:ident) => {
        impl maui::ParentElement for $name {
            fn extend(&mut self, children: impl IntoIterator<Item = maui::AnyElement>) {
                self.children.extend(children);
            }
        }
    };
}
use parent;
