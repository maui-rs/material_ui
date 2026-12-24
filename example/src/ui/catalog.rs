use super::*;
use components::sample;
use std::rc::Rc;

pub(super) fn open(_: &ClickEvent, w: &mut Window, cx: &mut App) {
    let examples = cx.new(|cx| Examples {
        banner: true,
        saved: false,
        expanded: true,
        sync: true,
        page: 0,
        selected: None,
        ascending: true,
        step: 0,
        order: vec!["Research", "Design", "Prototype", "Review"],
        form: cx.new(|_| {
            FormState::new([
                FormField::typed("priority", "Priority", 2u8, |f| {
                    DropdownMenu::entries(
                        "priority",
                        f.label,
                        [
                            MenuEntry::new(1, "Low"),
                            MenuEntry::new(2, "Normal"),
                            MenuEntry::new(3, "High").icon(Icon::Star),
                        ],
                        Some(f.value),
                        f.change,
                    )
                    .track_focus(&f.focus)
                    .searchable(true)
                })
                .into(),
                FormField::typed("remind", "Send a reminder", true, |f| {
                    SwitchListTile::new("remind", f.label, f.value, f.change).track_focus(&f.focus)
                })
                .into(),
            ])
            .on_submit(|values, w, cx| {
                let priority = values.get::<u8>("priority").unwrap();
                let reminders = if values.get::<bool>("remind") == Some(&true) {
                    "on"
                } else {
                    "off"
                };
                notice(
                    format!("Priority {priority} · Reminders {reminders}"),
                    w,
                    cx,
                );
            })
        }),
    });
    Navigator::push::<(), _>("More components", w, cx, move |_, _, _| examples.clone()).detach();
}

struct Examples {
    banner: bool,
    saved: bool,
    expanded: bool,
    sync: bool,
    page: usize,
    selected: Option<usize>,
    ascending: bool,
    step: usize,
    order: Vec<&'static str>,
    form: maui::Entity<FormState>,
}
struct PaletteRows {
    ascending: bool,
    selected: Option<usize>,
}
impl PaletteRows {
    fn index(&self, row: usize) -> usize {
        if self.ascending {
            row
        } else {
            SEEDS.len() - row - 1
        }
    }
}
impl DataTableSource for PaletteRows {
    fn row_count(&self) -> usize {
        SEEDS.len()
    }
    fn selected(&self, row: usize) -> bool {
        self.selected == Some(self.index(row))
    }
    fn cell(&self, r: usize, col: usize, _: &mut Window, _: &mut App) -> maui::AnyElement {
        let i = self.index(r);
        let (name, color) = SEEDS[i];
        if col == 0 {
            (i + 1).to_string().into_any_element()
        } else {
            row()
                .gap(px(10.))
                .child(Shape::Circle.draw(18., rgb(color)))
                .child(name)
                .into_any_element()
        }
    }
}

fn about(w: &mut Window, cx: &mut App) {
    AboutDialog::new("Material UI Gallery", "1.0.2")
        .description("Material 3 components built with MAUI.")
        .licenses(LicensePage::new().license("material_ui", include_str!("../../../LICENSE")))
        .show(w, cx)
        .detach()
}
impl Render for Examples {
    fn render(&mut self, w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let header = SliverAppBar::new(
            AppBar::new("examples", "More components")
                .leading(
                    IconButton::new("back", "Back to gallery", Icon::Back).on_click(|_, w, _| {
                        Navigator::pop(w);
                    }),
                )
                .child(
                    IconButton::new("about", "About", Icon::Symbol(icons::ICON_INFO))
                        .on_click(|_, w, cx| about(w, cx)),
                ),
        )
        .floating(true)
        .snap(true)
        .flexible_space(FlexibleSpaceBar::new(
            row()
                .justify_center()
                .size_full()
                .gap(px(18.))
                .bg(c.surface_container_low)
                .child(Shape::Circle.draw(40., c.tertiary))
                .child(Shape::Clover8Leaf.draw(52., c.primary))
                .child(Shape::Circle.draw(40., c.secondary)),
            88.,
        ));
        let menu = MenuBar::new("actions")
            .child(
                MenuAnchor::new("file", "File")
                    .item(
                        MenuItem::new("New", |w, cx| notice("New project", w, cx))
                            .icon(Icon::Add)
                            .shortcut("ctrl-n"),
                    )
                    .item(SubmenuButton::new(
                        "Export",
                        ["PNG", "SVG"].map(|format| {
                            MenuItem::new(format, move |w, cx| {
                                notice(format!("{format} selected"), w, cx)
                            })
                        }),
                    ))
                    .item(MenuItem::new("Print", |_, _| {}).disabled(true)),
            )
            .child(MenuAnchor::new("help", "Help").item(MenuItem::new("About", about)));
        let list = self.order.clone();
        let owner = cx.weak_entity();
        let reorder = ReorderableListView::new(
            "tasks",
            list.len(),
            48.,
            move |i, _, _| div().pl(px(12.)).child(list[i]),
            move |i, j, _, cx| {
                let _ = owner.update(cx, |s, cx| {
                    let item = s.order.remove(i);
                    s.order.insert(j, item);
                    cx.notify()
                });
            },
        );
        let source = Rc::new(PaletteRows {
            ascending: self.ascending,
            selected: self.selected,
        });
        let rows = source.clone();
        let table = DataTable::new(
            "palette",
            [
                DataColumn::new("#")
                    .width(78.)
                    .on_sort(cx.processor(|s, v, _, cx| {
                        s.ascending = v;
                        cx.notify()
                    })),
                DataColumn::new("Color").width(
                    (f32::from(w.fully_visible_bounds().size.width).min(600.) - 110.).max(152.),
                ),
            ],
            source,
        )
        .sorted(0, self.ascending)
        .on_select(cx.processor(move |s, r, _, cx| {
            s.selected = Some(rows.index(r));
            cx.notify()
        }));
        let pages = PaginatedDataTable::new(
            table,
            3,
            self.page,
            cx.processor(|s, i, _, cx| {
                s.page = i;
                cx.notify()
            }),
        );
        let options = ExpansionPanel::new(
            "prefs",
            "Preferences",
            self.expanded,
            cx.processor(|s, b, _, cx| {
                s.expanded = b;
                cx.notify()
            }),
        )
        .child(CheckboxListTile::new(
            "sync",
            "Sync files",
            self.sync,
            cx.processor(|s, b, _, cx| {
                s.sync = b;
                cx.notify()
            }),
        ))
        .child(RadioListTile::new(
            "local",
            "Only on this device",
            !self.sync,
            cx.processor(|s, _, _, cx| {
                s.sync = false;
                cx.notify()
            }),
        ));
        let steps = Stepper::new(
            "setup",
            self.step,
            cx.processor(|s, i, _, cx| {
                s.step = i;
                cx.notify()
            }),
        )
        .step(Step::new(
            "Choose a name",
            SelectableText::new("name", "Material UI Gallery"),
        ))
        .step(Step::new("Review", "Ready to share"))
        .on_finish(|w, cx| notice("All done", w, cx));
        let demo = column()
            .p(px(16.))
            .gap(px(20.))
            .flex_none()
            .w_full()
            .max_w(px(600.))
            .when(self.banner, |el| {
                el.child(
                    MaterialBanner::new(
                        "intro",
                        "Try the controls below. Drag a row by its handle to change the order.",
                    )
                    .action(
                        Button::new("dismiss", "Dismiss")
                            .style(ButtonStyle::Text)
                            .on_click(cx.listener(|s, _, _, cx| {
                                s.banner = false;
                                cx.notify()
                            })),
                    ),
                )
            })
            .child(sample(t, "Menus", "MenuBar · MenuAnchor · SubmenuButton").child(menu))
            .child(
                sample(
                    t,
                    "Expandable lists",
                    "ExpansionPanel · CheckboxListTile · RadioListTile",
                )
                .child(options),
            )
            .child(
                sample(t, "Pagination", "PaginatedDataTable · DataTableSource")
                    .child(div().w_full().h(px(266.)).child(pages)),
            )
            .child(
                sample(t, "Task order", "ReorderableListView")
                    .child(div().h(px(192.)).w_full().child(reorder)),
            )
            .child(
                sample(
                    t,
                    "Form values",
                    "FormField · DropdownMenu · SwitchListTile",
                )
                .child(Form::new("settings", &self.form).submit_button("Save")),
            )
            .child(sample(t, "Steps", "Stepper · SelectableText").child(steps))
            .child(
                sample(
                    t,
                    "Ink effects",
                    "Material · InkResponse · InkWell · WidgetStateProperty",
                )
                .child(
                    Material::new("ink")
                        .radius(t.corners.large)
                        .colors(c.surface_container, c.on_surface)
                        .child(
                            row()
                                .p(px(10.))
                                .items_center()
                                .gap(px(12.))
                                .child(
                                    InkResponse::new("preview", "Preview ink")
                                        .on_click(|_, _, _| {})
                                        .child(div().p(px(12.)).child(Icon::Star)),
                                )
                                .child(div().flex_1().child("Project palette"))
                                .child(
                                    WidgetStateProperty::resolve_with(move |s| {
                                        if s.input.pressed {
                                            (c.tertiary, c.on_tertiary)
                                        } else if s.selected {
                                            (c.primary, c.on_primary)
                                        } else if s.input.hovered {
                                            (c.primary_container, c.on_primary_container)
                                        } else {
                                            (c.surface, c.on_surface)
                                        }
                                    })
                                    .scope(
                                        InkWell::new("save", "Save palette")
                                            .radius(t.corners.medium)
                                            .selected(self.saved)
                                            .on_click(cx.listener(|s, _, _, cx| {
                                                s.saved = !s.saved;
                                                cx.notify()
                                            }))
                                            .child(div().p(px(12.)).child(if self.saved {
                                                "Saved"
                                            } else {
                                                "Save"
                                            })),
                                    ),
                                ),
                        ),
                ),
            );
        NestedScrollView::new("advanced", header)
            .child(row().justify_center().flex_none().child(demo))
    }
}
