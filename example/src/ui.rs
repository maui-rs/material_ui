use material_ui::{symbols::rounded as icons, *};
use maui::{App, ClickEvent, Context, Div, Role, ScrollHandle, Window, div, prelude::*, px, rgb};

mod catalog;
mod components;
mod foundations;
mod selection;

use components::Components;

const TWO_COLUMNS: f32 = 1000.;

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Screen {
    #[default]
    Components,
    Color,
    Typography,
    Elevation,
}

impl Screen {
    const ALL: [Self; 4] = [
        Self::Components,
        Self::Color,
        Self::Typography,
        Self::Elevation,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Components => "Components",
            Self::Color => "Color",
            Self::Typography => "Typography",
            Self::Elevation => "Elevation",
        }
    }

    fn icons(self) -> (Icon, Icon) {
        let (outline, filled) = match self {
            Self::Components => (icons::ICON_WIDGETS, icons::filled::ICON_WIDGETS),
            Self::Color => (icons::ICON_FORMAT_PAINT, icons::filled::ICON_FORMAT_PAINT),
            Self::Typography => (icons::ICON_TEXT_SNIPPET, icons::filled::ICON_TEXT_SNIPPET),
            Self::Elevation => (icons::ICON_LAYERS, icons::filled::ICON_LAYERS),
        };
        (Icon::Symbol(outline), Icon::Symbol(filled))
    }
}

const SEEDS: [(&str, u32); 9] = [
    ("M3 baseline", 0x6750a4),
    ("Indigo", 0x3f51b5),
    ("Blue", 0x2196f3),
    ("Teal", 0x009688),
    ("Green", 0x4caf50),
    ("Yellow", 0xffeb3b),
    ("Orange", 0xff9800),
    ("Deep orange", 0xff5722),
    ("Pink", 0xe91e63),
];

#[derive(Default)]
pub(crate) struct Gallery {
    screen: Screen,
    seed: usize,
    dark: Option<bool>,
    emphasized: bool,
    samples: Components,
    columns: [ScrollHandle; 2],
}

fn row() -> Div {
    div().flex().items_center()
}

fn column() -> Div {
    div().flex().flex_col()
}

fn heading(title: &'static str, level: usize, style: TypeStyle) -> impl IntoElement {
    div()
        .id(title)
        .role(Role::Heading)
        .aria_level(level)
        .aria_label(title)
        .type_style(style)
        .child(title)
}

fn notice(message: impl Into<maui::SharedString>, w: &mut Window, cx: &mut App) {
    w.clear_notices();
    Snackbar::new("feedback", message)
        .action("Close", |_, _, _| {})
        .show(w, cx)
        .detach()
}

fn announce(message: &'static str) -> impl Fn(&ClickEvent, &mut Window, &mut App) {
    move |_, w, cx| notice(message, w, cx)
}

fn on_pick<T: 'static>(
    cx: &Context<Gallery>,
    result: maui::ui::Presentation<T>,
    save: fn(&mut Gallery, T, &mut App),
) {
    cx.spawn(async move |view, cx| {
        if let Some(value) = result.await {
            let _ = view.update(cx, |s, cx| {
                save(s, value, cx);
                cx.notify()
            });
        }
    })
    .detach()
}

impl Gallery {
    fn apply_theme(&self, cx: &mut App) {
        let themes = Themes::from_seed(rgb(SEEDS[self.seed].1));
        match self.dark {
            Some(true) => themes.dark.install(cx),
            Some(false) => themes.light.install(cx),
            None => themes.install(cx),
        }
    }

    fn choose_seed(&self, w: &mut Window, cx: &mut Context<Self>) {
        let selected = self.seed;
        let reply = Dialog::show(w, cx, move |answer, w, cx| {
            let t = Theme::current(w, cx);
            let close = answer.clone();
            Dialog::new("seed-dialog", "Seed color", move |w, _| {
                close.dismiss(w);
            })
            .child(
                column().children(SEEDS.iter().enumerate().map(|(i, &(name, color))| {
                    let answer = answer.clone();
                    ListTile::new(("seed", i), name)
                        .leading(Shape::Circle.draw(24., rgb(color)))
                        .selected(selected == i)
                        .when(selected == i, |tile| {
                            tile.trailing(Icon::Check.draw(22., t.colors.primary))
                        })
                        .on_click(move |_, w, _| {
                            answer.finish(i, w);
                        })
                })),
            )
            .action(
                Button::new("cancel", "Cancel")
                    .style(ButtonStyle::Text)
                    .on_click(move |_, w, _| {
                        answer.dismiss(w);
                    }),
            )
        });
        on_pick(cx, reply, |s, seed, cx| {
            s.seed = seed;
            s.apply_theme(cx);
        })
    }

    fn app_bar(&self, t: Theme, cx: &Context<Self>) -> AppBar {
        let dark = t.colors.surface.l < 0.5;
        let (mode, icon) = if dark {
            ("Switch to light mode", icons::ICON_LIGHT_MODE)
        } else {
            ("Switch to dark mode", icons::ICON_DARK_MODE)
        };
        AppBar::new("gallery", "Material 3")
            .leading(Shape::Flower.draw(32., t.colors.primary))
            .when(self.screen == Screen::Components, |bar| {
                bar.child(Tooltip::new(
                    "groups-tip",
                    "Jump to group",
                    IconButton::new(
                        "groups",
                        "Jump to group",
                        Icon::Symbol(icons::ICON_FORMAT_LIST_BULLETED),
                    )
                    .on_click(cx.listener(Self::group_menu)),
                ))
            })
            .child(Tooltip::new(
                "mode-tip",
                mode,
                IconButton::new("mode", mode, Icon::Symbol(icon)).on_click(cx.listener(
                    move |s, _, _, cx| {
                        s.dark = Some(!dark);
                        s.apply_theme(cx);
                        cx.notify()
                    },
                )),
            ))
            .child(Tooltip::new(
                "palette-tip",
                format!("Seed color · {}", SEEDS[self.seed].0),
                IconButton::new(
                    "palette",
                    "Choose seed color",
                    Icon::Symbol(icons::ICON_PALETTE),
                )
                .on_click(cx.listener(|s, _, w, cx| s.choose_seed(w, cx))),
            ))
    }
}

impl Render for Gallery {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let width = f32::from(w.fully_visible_bounds().size.width);
        let rail = width >= 600.;
        let wide = width >= TWO_COLUMNS;
        let expanded = width >= 1500.;
        let labels = Screen::ALL.map(Screen::label);
        let icons = Screen::ALL.map(Screen::icons);
        let select = cx.processor(|s, i: usize, w, cx| {
            s.screen = Screen::ALL[i];
            w.clear_notices();
            cx.notify()
        });
        let page = Scaffold::new().app_bar(self.app_bar(t, cx));
        let page = if rail {
            page.sidebar(
                NavigationRail::new("gallery-rail", labels, self.screen as usize, select)
                    .icon_pairs(icons)
                    .expanded(expanded)
                    .label("Gallery"),
            )
        } else {
            page.navigation(
                NavigationBar::new("gallery-bar", labels, self.screen as usize, select)
                    .icon_pairs(icons)
                    .label("Gallery"),
            )
        };
        let body_width = if rail {
            width - NavigationRail::width(expanded)
        } else {
            width
        };
        let content = match self.screen {
            Screen::Components => self.components(t, wide, body_width, cx),
            Screen::Color => foundations::colors(t, body_width),
            Screen::Typography => self.typography(t, body_width, cx),
            Screen::Elevation => foundations::elevation(t, body_width),
        };
        page.child(PageTransition::new(
            "gallery-page",
            self.screen as usize,
            content,
        ))
    }
}

#[cfg(all(
    test,
    any(target_os = "macos", target_os = "linux", target_os = "windows")
))]
mod screenshots;

#[cfg(test)]
mod tests;
