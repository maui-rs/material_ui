use super::*;
use symbols::rounded::*;

/// Scalable path icons, painted by the same renderer as the controls.
#[derive(Clone, Copy, Debug, PartialEq, Eq, maui::IntoElement)]
pub enum Icon {
    Add,
    Remove,
    Check,
    Close,
    Menu,
    Search,
    Back,
    Next,
    Down,
    Up,
    Home,
    Clock,
    Calendar,
    Star,
    Edit,
    /// A static SVG from any Material Symbols family, linked on demand.
    Symbol(&'static str),
}
impl Icon {
    pub fn data(self) -> &'static str {
        match self {
            Self::Symbol(data) => data,
            Self::Add => ICON_ADD,
            Self::Remove => ICON_REMOVE,
            Self::Check => ICON_CHECK,
            Self::Close => ICON_CLOSE,
            Self::Menu => ICON_MENU,
            Self::Search => ICON_SEARCH,
            Self::Back => ICON_CHEVRON_LEFT,
            Self::Next => ICON_CHEVRON_RIGHT,
            Self::Down => ICON_KEYBOARD_ARROW_DOWN,
            Self::Up => ICON_KEYBOARD_ARROW_UP,
            Self::Home => ICON_HOME,
            Self::Clock => ICON_SCHEDULE,
            Self::Calendar => ICON_CALENDAR_MONTH,
            Self::Star => ICON_STAR,
            Self::Edit => ICON_EDIT,
        }
    }
    pub fn draw(self, size: f32, color: Hsla) -> impl IntoElement {
        maui::svg()
            .data(self.data().as_bytes())
            .size(px(size))
            .text_color(color)
            .flex_none()
    }
}
#[derive(PartialEq)]
pub(crate) struct IconSize(pub f32);
impl RenderOnce for Icon {
    fn render(self, w: &mut Window, _: &mut App) -> impl IntoElement {
        self.draw(
            w.inherited::<IconSize>().map_or(24., |s| s.0),
            w.text_style().color,
        )
    }
}
