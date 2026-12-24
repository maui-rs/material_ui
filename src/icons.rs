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

/// Reserve a single slot while two glyphs cross-fade.
pub(crate) fn icon_pair(from: AnyElement, to: AnyElement, diameter: f32, active: f32) -> Div {
    let layer = |glyph, alpha| {
        center()
            .absolute()
            .top_0()
            .left_0()
            .size_full()
            .opacity(alpha)
            .child(glyph)
    };
    center()
        .relative()
        .size(px(diameter))
        .when(active < 1., |el| el.child(layer(from, 1. - active)))
        .when(active > 0., |el| el.child(layer(to, active)))
}

/// Directional navigation actions use the current window and inherited labels.
#[derive(maui::IntoElement)]
pub struct NavigationButton {
    id: ElementId,
    icon: Icon,
    open: Option<WindowCallback>,
}
impl NavigationButton {
    pub fn back(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: Icon::Back,
            open: None,
        }
    }
    pub fn close(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            icon: Icon::Close,
            open: None,
        }
    }
    pub fn drawer(
        id: impl Into<ElementId>,
        open: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            id: id.into(),
            icon: Icon::Menu,
            open: Some(Rc::new(open)),
        }
    }
}
impl RenderOnce for NavigationButton {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let strings = MaterialStrings::current(w, cx);
        let label = match self.icon {
            Icon::Close => strings.close,
            Icon::Menu => strings.open_drawer,
            _ => strings.back,
        };
        IconButton::new(self.id, label, self.icon.directional(w)).on_click(move |_, w, cx| {
            if let Some(open) = &self.open {
                open(w, cx)
            } else {
                Navigator::pop(w);
            }
        })
    }
}
impl Icon {
    pub fn directional(self, w: &Window) -> Self {
        match (self, w.system_preferences().right_to_left) {
            (Self::Back, true) => Self::Next,
            (Self::Next, true) => Self::Back,
            _ => self,
        }
    }
}
