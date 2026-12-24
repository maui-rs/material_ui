use super::*;
use std::collections::BTreeSet;

const GROUPS: [&str; 6] = [
    "Actions",
    "Communication",
    "Containment",
    "Navigation",
    "Selection",
    "Text inputs",
];

pub(super) struct Components {
    icons: [bool; 4],
    period: usize,
    sizes: BTreeSet<usize>,
    format: [bool; 3],
    progress: f64,
    inbox: usize,
    slide: usize,
    destination: usize,
    favorite: bool,
    tab: TabController,
    recent: Vec<String>,
    search: String,
    pub(super) controls: selection::Controls,
}

impl Default for Components {
    fn default() -> Self {
        Self {
            icons: [true, false, true, false],
            period: 1,
            sizes: [1, 2].into(),
            format: [true, false, false],
            progress: 65.,
            inbox: 1,
            slide: 0,
            destination: 0,
            favorite: false,
            tab: TabController::new(3, 0),
            recent: vec!["Indigo".to_owned()],
            search: String::new(),
            controls: selection::Controls::default(),
        }
    }
}

pub(super) fn change<T: 'static>(
    cx: &Context<Gallery>,
    update: impl Fn(&mut Components, T) + 'static,
) -> impl Fn(T, &mut Window, &mut App) + 'static {
    cx.processor(move |s, value, _, cx| {
        update(&mut s.samples, value);
        cx.notify()
    })
}

pub(super) fn edit(
    cx: &Context<Gallery>,
    field: fn(&mut Components) -> &mut String,
) -> impl Fn(String, &mut App) + 'static {
    let gallery = cx.weak_entity();
    move |value, cx| {
        let _ = gallery.update(cx, |s, cx| {
            *field(&mut s.samples) = value;
            cx.notify()
        });
    }
}

pub(super) fn wrap() -> Div {
    row().w_full().justify_center().flex_wrap().gap(px(10.))
}

pub(super) fn sample(t: Theme, title: &'static str, api: &'static str) -> Div {
    column().w_full().max_w(px(448.)).gap(px(12.)).child(
        row()
            .justify_center()
            .child(heading(title, 3, t.typography.title_medium))
            .child(Tooltip::new(
                (maui::ElementId::from(title), "info"),
                api,
                IconButton::new(
                    "info",
                    format!("About {title}"),
                    Icon::Symbol(icons::ICON_INFO),
                )
                .size(ButtonSize::ExtraSmall)
                .on_click(announce(api)),
            )),
    )
}

impl Gallery {
    pub(super) fn group_menu(
        &mut self,
        event: &ClickEvent,
        w: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let at = event.position();
        let columns = self.columns.clone();
        Menu::show(w, cx, move |reply: maui::ui::Response<()>, _, _| {
            let mut menu = Menu::new("index", "Component groups", at, move |w, _| {
                reply.dismiss(w);
            });
            for (i, name) in GROUPS.into_iter().enumerate() {
                let columns = columns.clone();
                menu = menu.item(name, move |_, w, _| {
                    let wide = w.fully_visible_bounds().size.width >= px(TWO_COLUMNS);
                    let per_column = GROUPS.len() / if wide { 2 } else { 1 };
                    columns[i / per_column].scroll_to_top_of_item(i % per_column);
                    w.refresh()
                });
            }
            menu
        })
        .detach()
    }

    pub(super) fn components(&self, t: Theme, wide: bool, width: f32, cx: &Context<Self>) -> Div {
        let compact = width < 390.;
        let groups = [
            self.samples.actions(t, compact, cx),
            self.samples.communication(t, cx),
            self.samples.containment(t, cx),
            self.samples.navigation(t, cx),
            self.samples.controls.selection(t, cx),
            self.samples.controls.text_inputs(t, cx),
        ];
        let mut groups = GROUPS.into_iter().zip(groups).map(|(title, items)| {
            row()
                .flex_none()
                .w_full()
                .justify_center()
                .px(px(8.))
                .pb(px(12.))
                .child(
                    column()
                        .w_full()
                        .max_w(px(720.))
                        .rounded(px(t.corners.large_increased))
                        .bg(t.colors.surface_container_low)
                        .items_center()
                        .px(px(if compact { 8. } else { 16. }))
                        .py(px(22.))
                        .gap(px(20.))
                        .child(heading(title, 2, t.typography.title_large))
                        .child(items),
                )
        });
        let mut body = row().size_full().px(px(if wide { 8. } else { 0. }));
        let columns = if wide {
            &self.columns[..]
        } else {
            &self.columns[..1]
        };
        let count = GROUPS.len() / columns.len();
        for (i, handle) in columns.iter().enumerate() {
            body = body.child(
                div().flex_1().min_w_0().h_full().child(
                    ScrollView::new(("components", i))
                        .track(handle)
                        .children(groups.by_ref().take(count)),
                ),
            );
        }
        body
    }
}

pub(super) fn group() -> Div {
    column().w_full().items_center().gap(px(26.))
}

impl Components {
    fn actions(&self, t: Theme, compact: bool, cx: &Context<Gallery>) -> Div {
        let buttons = [
            ("Elevated", ButtonStyle::Elevated),
            ("Filled", ButtonStyle::Filled),
            (
                if compact { "Tonal" } else { "Filled tonal" },
                ButtonStyle::Tonal,
            ),
            ("Outlined", ButtonStyle::Outlined),
            ("Text", ButtonStyle::Text),
        ];
        let common = row()
            .justify_center()
            .gap(px(if compact { 6. } else { 14. }))
            .children((0..3).map(|col| {
                column()
                    .gap(px(10.))
                    .children(buttons.into_iter().enumerate().map(|(i, (name, style))| {
                        let label = if col == 1 { "Icon" } else { name };
                        Button::new(("common", col * buttons.len() + i), label)
                            .style(style)
                            .when(col == 1, |b| b.icon(Icon::Add))
                            .disabled(col == 2)
                            .on_click(move |_, w, cx| notice(format!("{name} button"), w, cx))
                    }))
            }));
        let fab = wrap()
            .child(
                FloatingActionButton::new("small-fab", "Small", Icon::Add)
                    .size(FabSize::Small)
                    .on_click(announce("Small FAB")),
            )
            .child(
                FloatingActionButton::new("create", "Create", Icon::Add)
                    .extended()
                    .on_click(show_sheet),
            )
            .child(
                FloatingActionButton::new("regular-fab", "Standard", Icon::Add)
                    .color(FabColor::SecondaryContainer)
                    .on_click(announce("Standard FAB")),
            )
            .child(
                FloatingActionButton::new("large-fab", "Large", Icon::Add)
                    .size(FabSize::Large)
                    .color(FabColor::TertiaryContainer)
                    .on_click(announce("Large FAB")),
            );
        let icon_buttons = wrap().children(
            [
                (
                    "Favorite",
                    icons::ICON_FAVORITE,
                    icons::filled::ICON_FAVORITE,
                    ButtonStyle::Filled,
                ),
                (
                    "Bookmark",
                    icons::ICON_BOOKMARK,
                    icons::filled::ICON_BOOKMARK,
                    ButtonStyle::Tonal,
                ),
                (
                    "Notifications",
                    icons::ICON_NOTIFICATIONS,
                    icons::filled::ICON_NOTIFICATIONS,
                    ButtonStyle::Outlined,
                ),
                (
                    "Star",
                    icons::ICON_STAR,
                    icons::filled::ICON_STAR,
                    ButtonStyle::Text,
                ),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (label, off, on, style))| {
                IconButton::new(("toggle", i), label, Icon::Symbol(off))
                    .selected_icon(Icon::Symbol(on))
                    .style(style)
                    .selected(self.icons[i])
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.samples.icons[i] ^= true;
                        cx.notify()
                    }))
            }),
        );
        let mut group_buttons = ButtonGroup::new("format").label("Formatting").connected();
        for (i, (name, icon)) in [
            ("Bold", icons::ICON_FORMAT_BOLD),
            ("Italic", icons::ICON_FORMAT_ITALIC),
            ("Underline", icons::ICON_FORMAT_UNDERLINED),
        ]
        .into_iter()
        .enumerate()
        {
            group_buttons = group_buttons.icon_button(
                IconButton::new(("style", i), name, Icon::Symbol(icon))
                    .style(ButtonStyle::Filled)
                    .selected(self.format[i])
                    .on_click(cx.listener(move |s, _, _, cx| {
                        s.samples.format[i] ^= true;
                        cx.notify()
                    })),
            );
        }
        group()
            .child(sample(t, "Common buttons", "Button · ButtonStyle").child(common))
            .child(
                sample(
                    t,
                    "Floating action buttons",
                    "FloatingActionButton · FabSize · FabColor",
                )
                .child(fab),
            )
            .child(sample(t, "Icon buttons", "IconButton · selected").child(icon_buttons))
            .child(
                sample(
                    t,
                    "Segmented buttons",
                    "SegmentedButton · single and multiple selection",
                )
                .child(
                    SegmentedButton::new(
                        "period",
                        ["Day", "Week", "Month"],
                        self.period,
                        change(cx, |s, i| s.period = i),
                    )
                    .label("Period"),
                )
                .child(
                    SegmentedButton::multiple(
                        "sizes",
                        ["S", "M", "L", "XL"],
                        self.sizes.iter().copied(),
                        change(cx, |s, sizes| s.sizes = sizes),
                    )
                    .label("Sizes"),
                ),
            )
            .child(
                sample(t, "Button groups", "ButtonGroup · SplitButton").child(
                    wrap().child(group_buttons).child(SplitButton::new(
                        "send",
                        Button::new("send-now", "Send")
                            .icon(Icon::Symbol(icons::ICON_SEND))
                            .on_click(announce("Message sent")),
                        IconButton::new("send-options", "Send options", Icon::Down)
                            .on_click(show_menu),
                    )),
                ),
            )
            .child(
                sample(t, "Floating toolbar", "FloatingToolbar · FabMenu").child(
                    wrap()
                        .child(
                            FloatingToolbar::new("toolbar", "Tools")
                                .vibrant()
                                .child(
                                    IconButton::new("draw", "Draw", Icon::Symbol(icons::ICON_DRAW))
                                        .on_click(announce("Draw")),
                                )
                                .child(
                                    IconButton::new(
                                        "attach",
                                        "Attach",
                                        Icon::Symbol(icons::ICON_ATTACH_FILE),
                                    )
                                    .on_click(show_sheet),
                                )
                                .child(
                                    IconButton::new(
                                        "share",
                                        "Share",
                                        Icon::Symbol(icons::ICON_SHARE),
                                    )
                                    .on_click(announce("Share")),
                                ),
                        )
                        .child(
                            FabMenu::new("fab-menu", "New item", Icon::Add)
                                .item("New note", Icon::Edit, announce("New note"))
                                .item(
                                    "New folder",
                                    Icon::Symbol(icons::ICON_FOLDER),
                                    announce("New folder"),
                                ),
                        ),
                ),
            )
    }

    fn communication(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let p = Some(self.progress as f32 / 100.);
        group()
            .child(
                sample(t, "Badges", "Badge · NavigationBar").child(
                    NavigationBar::new(
                        "inbox",
                        ["Mail", "Chat", "Meet"],
                        self.inbox,
                        change(cx, |s, i| s.inbox = i),
                    )
                    .horizontal(false)
                    .icons([
                        Badge::new("99+").over(Icon::Symbol(icons::ICON_MAIL)),
                        Badge::new("10").over(Icon::Symbol(icons::ICON_CHAT_BUBBLE)),
                        Badge::new("").over(Icon::Symbol(icons::ICON_VIDEOCAM)),
                    ]),
                ),
            )
            .child(
                sample(
                    t,
                    "Progress indicators",
                    "ProgressIndicator · LoadingIndicator",
                )
                .child(
                    wrap()
                        .gap(px(24.))
                        .child(ProgressIndicator::new("circular", "Progress", p).circular())
                        .child(ProgressIndicator::new("busy", "Working", None).circular())
                        .child(
                            ProgressIndicator::new("waves", "Wavy progress", p)
                                .circular()
                                .wavy(),
                        )
                        .child(LoadingIndicator::new("loading", "Loading").contained()),
                )
                .child(ProgressIndicator::new("linear", "Linear progress", p))
                .child(ProgressIndicator::new("wave", "Wavy linear progress", p).wavy())
                .child(Slider::new(
                    "progress",
                    "Progress value",
                    ValueRange::new(0., 100.).step(1.),
                    self.progress,
                    change(cx, |s, p| s.progress = p),
                )),
            )
            .child(
                sample(t, "Snackbar", "Snackbar · action · show").child(
                    wrap().child(
                        Button::new("snackbar", "Show snackbar")
                            .on_click(announce("This is a snackbar")),
                    ),
                ),
            )
    }

    fn containment(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let c = t.colors;
        let colors = [
            (c.primary_container, c.on_primary_container),
            (c.tertiary_container, c.on_tertiary_container),
            (c.secondary_container, c.on_secondary_container),
            (c.primary, c.on_primary),
        ];
        let cards = row().w_full().justify_center().gap(px(6.)).children(
            [
                ("Elevated", Card::new().elevated()),
                ("Filled", Card::new()),
                ("Outlined", Card::new().outlined()),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (name, card))| {
                div().flex_1().min_w_0().max_w(px(136.)).child(
                    card.child(
                        row().justify_end().child(
                            IconButton::new(
                                ("card-menu", i),
                                "Card actions",
                                Icon::Symbol(icons::ICON_MORE_VERT),
                            )
                            .on_click(show_sheet),
                        ),
                    )
                    .child(div().type_style(t.typography.label_medium).child(name)),
                )
            }),
        );
        group()
            .child(sample(t, "Bottom sheet", "BottomSheet").child(
                wrap().child(Button::new("sheet", "Show bottom sheet").on_click(show_sheet)),
            ))
            .child(
                sample(t, "Cards", "Card · elevated · outlined")
                    .child(cards)
                    .child(
                        Card::interactive("more-components", "More components")
                            .outlined()
                            .on_click(super::catalog::open)
                            .child(
                                row()
                                    .justify_between()
                                    .child("More components")
                                    .child(Icon::Next),
                            ),
                    ),
            )
            .child(
                sample(t, "Carousel", "Carousel · weights [6, 3, 1] · Shape").child(
                    div().w_full().h(px(202.)).child(
                        Carousel::new(
                            "shapes",
                            "Material shapes",
                            Shape::ALL.len(),
                            self.slide,
                            move |i, _, _| {
                                let (bg, fg) = colors[i % colors.len()];
                                let shape = Shape::ALL
                                    [(Shape::Clover8Leaf as usize + i) % Shape::ALL.len()];
                                row()
                                    .size_full()
                                    .justify_center()
                                    .px(maui::relative(0.12))
                                    .bg(bg)
                                    .child(shape.draw(92., fg))
                            },
                            change(cx, |s, i| s.slide = i),
                        )
                        .weights([6, 3, 1]),
                    ),
                ),
            )
            .child(
                sample(t, "Dialogs", "Dialog · Navigator").child(
                    wrap()
                        .child(Button::new("dialog", "Show dialog").on_click(show_dialog))
                        .child(
                            Button::new("shapes-route", "All shapes")
                                .style(ButtonStyle::Tonal)
                                .on_click(show_shapes),
                        ),
                ),
            )
            .child(
                sample(t, "Lists and dividers", "ListTile · Avatar · Divider").child(
                    column()
                        .child(
                            ListTile::new("contact", "Alex Morgan")
                                .subtitle("Design team")
                                .leading(Avatar::new("A")),
                        )
                        .child(Divider::new())
                        .child(
                            ListTile::new("contact-2", "Sam Lee")
                                .subtitle("Engineering")
                                .leading(Avatar::new("S")),
                        ),
                ),
            )
    }
}

pub(super) fn show_sheet(_: &ClickEvent, w: &mut Window, cx: &mut App) {
    BottomSheet::show(w, cx, |answer: maui::ui::Response<()>, _, _| {
        let dismiss = answer.clone();
        BottomSheet::new("sheet", "Add to project", move |w, _| {
            dismiss.dismiss(w);
        })
        .detents([0.42, 0.85])
        .children(
            [
                ("Photo", icons::ICON_PHOTO),
                ("Document", icons::ICON_ATTACH_FILE),
                ("Folder", icons::ICON_FOLDER),
            ]
            .into_iter()
            .map(|(label, icon)| {
                let answer = answer.clone();
                ListTile::new(label, label)
                    .leading(Icon::Symbol(icon))
                    .on_click(move |_, w, cx| {
                        answer.finish((), w);
                        notice(format!("{label} selected"), w, cx)
                    })
            }),
        )
    })
    .detach()
}

fn show_menu(e: &ClickEvent, w: &mut Window, cx: &mut App) {
    let at = e.position();
    Menu::show(w, cx, move |reply: maui::ui::Response<()>, _, _| {
        Menu::new("send-menu", "Send options", at, move |w, _| {
            reply.dismiss(w);
        })
        .item("Send later", announce("Send later"))
        .item("Save draft", announce("Draft saved"))
        .disabled_item("Undo send")
    })
    .detach()
}

fn show_dialog(_: &ClickEvent, w: &mut Window, cx: &mut App) {
    Dialog::confirm("Discard changes?")
        .message("Your unsaved changes will be lost.")
        .confirm_label("Discard")
        .show(w, cx)
        .detach()
}

pub(super) fn show_shapes(_: &ClickEvent, w: &mut Window, cx: &mut App) {
    Navigator::push(
        "Material shapes",
        w,
        cx,
        |reply: maui::ui::Response<()>, w, cx| {
            let t = Theme::current(w, cx);
            let c = t.colors;
            let colors = [
                (c.primary_container, c.on_primary_container),
                (c.tertiary_container, c.on_tertiary_container),
                (c.secondary_container, c.on_secondary_container),
                (c.primary, c.on_primary),
            ];
            Scaffold::new()
                .app_bar(AppBar::new("shapes-header", "Material shapes").leading(
                    IconButton::new("back", "Back", Icon::Back).on_click(move |_, w, _| {
                        reply.dismiss(w);
                    }),
                ))
                .child(ScrollView::new("all-shapes").child(
                    row().w_full().justify_center().child(
                        wrap().max_w(px(800.)).p(px(16.)).children(
                            Shape::ALL.iter().enumerate().map(|(i, &shape)| {
                                let (bg, fg) = colors[i % colors.len()];
                                let label = format!("{shape:?}");
                                column()
                                    .w(px(136.))
                                    .items_center()
                                    .gap(px(12.))
                                    .py(px(16.))
                                    .rounded(px(t.corners.large))
                                    .bg(bg)
                                    .text_color(fg)
                                    .type_style(t.typography.label_large)
                                    .child(shape.draw(64., fg))
                                    .child(label)
                            }),
                        ),
                    ),
                ))
        },
    )
    .detach()
}

const DESTINATIONS: [&str; 3] = ["Explore", "Pets", "Account"];
const DESTINATION_ICONS: [Icon; 3] = [
    Icon::Symbol(icons::ICON_EXPLORE),
    Icon::Symbol(icons::ICON_PETS),
    Icon::Symbol(icons::ICON_ACCOUNT_CIRCLE),
];

impl Gallery {
    pub(super) fn open_drawer(&mut self, _: &ClickEvent, w: &mut Window, cx: &mut Context<Self>) {
        let destination = self.samples.destination;
        let result = Drawer::show("Destinations", w, cx, move |select| {
            Drawer::new("drawer", DESTINATIONS, destination, select).icons(DESTINATION_ICONS)
        });
        on_pick(cx, result, |s, i, _| s.samples.destination = i)
    }
}

impl Components {
    pub(super) fn color_search(&self, cx: &Context<Gallery>) -> SearchAnchor {
        SearchAnchor::new(
            "search",
            self.search.clone(),
            Suggestions::new(SEEDS.map(|p| p.0)),
            edit(cx, |s| &mut s.search),
        )
        .label("Search colors")
        .full_screen(true)
        .empty_message("No matching colors")
        .history(Suggestions::new(self.recent.clone()))
        .on_select(change(cx, |s, name: maui::SharedString| {
            s.recent.retain(|v| v != name.as_str());
            s.recent.insert(0, name.to_string());
            s.recent.truncate(4);
        }))
    }

    fn navigation(&self, t: Theme, cx: &Context<Gallery>) -> Div {
        let c = t.colors;
        let destination = self.destination;
        let choose = || change(cx, |s, i| s.destination = i);
        let favorite = IconButton::new("like", "Like", Icon::Symbol(icons::ICON_FAVORITE))
            .selected_icon(Icon::Symbol(icons::filled::ICON_FAVORITE))
            .selected(self.favorite)
            .on_click(cx.listener(|s, _, _, cx| {
                s.samples.favorite ^= true;
                cx.notify()
            }));
        let bottom = BottomAppBar::new()
            .label("Actions bar")
            .child(
                IconButton::new("more", "More actions", Icon::Symbol(icons::ICON_MORE_VERT))
                    .on_click(show_menu),
            )
            .child(
                IconButton::new(
                    "browse",
                    "Browse shapes",
                    Icon::Symbol(icons::ICON_CATEGORY),
                )
                .on_click(show_shapes),
            )
            .child(favorite)
            .floating_action_button(
                FloatingActionButton::new("add", "Add", Icon::Add).on_click(show_sheet),
            );
        let nav = NavigationBar::new("nav-example", DESTINATIONS, destination, choose())
            .horizontal(false)
            .icons(DESTINATION_ICONS)
            .label("Example navigation bar");
        let rail = row()
            .w_full()
            .h(px(210.))
            .bg(c.surface)
            .child(
                NavigationRail::new("rail-example", DESTINATIONS, destination, choose())
                    .icons(DESTINATION_ICONS)
                    .label("Example navigation rail"),
            )
            .child(
                column()
                    .items_center()
                    .justify_center()
                    .flex_1()
                    .gap(px(12.))
                    .child(DESTINATION_ICONS[destination].draw(52., c.primary))
                    .child(DESTINATIONS[destination]),
            );
        let drawer = Button::new("open-drawer", "Show navigation drawer")
            .style(ButtonStyle::Outlined)
            .icon(Icon::Menu)
            .on_click(cx.listener(Gallery::open_drawer));
        let menu = || {
            IconButton::new("menu", "Open drawer", Icon::Menu)
                .on_click(cx.listener(Gallery::open_drawer))
        };
        let tabs = Tabs::controlled("tabs", ["Video", "Photos", "Audio"], &self.tab).label("Media");
        let media = [
            icons::ICON_VIDEOCAM,
            icons::ICON_PHOTO,
            icons::ICON_MUSIC_NOTE,
        ];
        let search = self.color_search(cx);
        group()
            .child(sample(t, "Bottom app bar", "BottomAppBar · FloatingActionButton").child(bottom))
            .child(sample(t, "Navigation bar", "NavigationBar").child(nav))
            .child(sample(t, "Navigation drawer", "Drawer").child(wrap().child(drawer)))
            .child(sample(t, "Navigation rail", "NavigationRail").child(rail))
            .child(sample(t, "Tabs", "Tabs · TabBarView").child(tabs).child(
                div().w_full().h(px(72.)).child(TabBarView::new(
                    "media-pages",
                    &self.tab,
                    move |i, _, _| {
                        row()
                            .size_full()
                            .justify_center()
                            .child(Icon::Symbol(media[i]).draw(32., c.primary))
                    },
                )),
            ))
            .child(sample(t, "Search", "SearchAnchor").child(search))
            .child(
                sample(t, "Top app bars", "AppBar · AppBarSize")
                    .child(
                        AppBar::new("small-bar", "Small")
                            .centered()
                            .leading(menu())
                            .child(
                                IconButton::new(
                                    "palette",
                                    "Choose color",
                                    Icon::Symbol(icons::ICON_PALETTE),
                                )
                                .on_click(cx.listener(|s, _, w, cx| s.choose_seed(w, cx))),
                            ),
                    )
                    .child(
                        AppBar::new("medium-bar", "Medium")
                            .size(AppBarSize::Medium)
                            .leading(menu())
                            .child(
                                IconButton::new("shapes", "View shapes", Icon::Star)
                                    .on_click(show_shapes),
                            ),
                    )
                    .child(
                        AppBar::new("large-bar", "Large")
                            .size(AppBarSize::Large)
                            .leading(menu())
                            .child(
                                IconButton::new("edit", "Add to project", Icon::Add)
                                    .on_click(show_sheet),
                            ),
                    ),
            )
    }
}
