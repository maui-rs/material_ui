//! Material 3 Expressive components built from MAUI elements.
//!
//! State belongs to the calling view. Give each interactive component a stable
//! ID, update its value in the callback and notify the view. Installing a theme
//! is optional. The default follows each window's system appearance.
mod buttons;
mod chips;
mod collections;
mod feedback;
mod form;
mod gestures;
mod icons;
mod ink;
mod inputs;
mod localization;
mod menus;
mod motion;
mod overlays;
mod pickers;
mod scroll_field;
mod selection;
mod shapes;
mod surfaces;
mod table;
mod theme;
mod toolbar;

pub use buttons::*;
pub use chips::*;
pub use collections::*;
pub use feedback::*;
pub use form::*;
pub use gestures::*;
pub use icons::*;
pub use ink::*;
pub use inputs::*;
pub use localization::*;
pub use maui::ui::{Selection, SelectionArea, Suggestions, TextController, ValueRange};
pub use md_icons as symbols;
pub use menus::*;
pub use motion::*;
pub use overlays::*;
pub use pickers::*;
pub use scroll_field::*;
pub use selection::*;
pub use shapes::*;
pub use surfaces::*;
pub use table::*;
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
    StateLayer::new(ink, background).apply(el, disabled, t)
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
