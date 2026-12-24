use super::*;

/// Content is requested only for visible cells. Keep sort order and selected
/// row keys in the source so pagination and sorting can share a single model.
pub trait DataTableSource: 'static {
    fn row_count(&self) -> usize;
    fn cell(&self, row: usize, column: usize, w: &mut Window, cx: &mut App) -> AnyElement;
    fn row_key(&self, row: usize) -> ElementId {
        row.into()
    }
    fn loading(&self) -> bool {
        false
    }
    fn selectable(&self, _row: usize) -> bool {
        true
    }
    /// Selected and selectable counts across all pages, without scanning offscreen rows.
    fn selection_counts(&self) -> Option<(usize, usize)> {
        None
    }
    fn selected(&self, _row: usize) -> bool {
        false
    }
}

#[derive(Clone)]
pub struct DataColumn {
    label: SharedString,
    width: f32,
    numeric: bool,
    sort: Option<Change<bool>>,
}
impl DataColumn {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self {
            label: label.into(),
            width: 160.,
            numeric: false,
            sort: None,
        }
    }
    pub fn width(mut self, value: f32) -> Self {
        self.width = value.max(48.);
        self
    }
    pub fn numeric(mut self, value: bool) -> Self {
        self.numeric = value;
        self
    }
    /// The callback receives true for ascending order.
    pub fn on_sort(mut self, sort: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.sort = Some(Rc::new(sort));
        self
    }
}
#[derive(maui::IntoElement)]
pub struct DataTable {
    id: ElementId,
    columns: Vec<DataColumn>,
    source: Rc<dyn DataTableSource>,
    order: Option<(usize, bool)>,
    select: Option<Change<usize>>,
    select_all: Option<Change<bool>>,
    height: Option<f32>,
    handle: Option<maui::ScrollHandle>,
}
impl DataTable {
    pub fn new(
        id: impl Into<ElementId>,
        columns: impl IntoIterator<Item = DataColumn>,
        source: Rc<dyn DataTableSource>,
    ) -> Self {
        Self {
            id: id.into(),
            columns: columns.into_iter().collect(),
            source,
            order: None,
            select: None,
            select_all: None,
            height: None,
            handle: None,
        }
    }
    pub fn sorted(mut self, column: usize, ascending: bool) -> Self {
        self.order = Some((column, ascending));
        self
    }
    pub fn on_select(mut self, change: impl Fn(usize, &mut Window, &mut App) + 'static) -> Self {
        self.select = Some(Rc::new(change));
        self
    }
    pub fn row_height(mut self, height: f32) -> Self {
        self.height = Some(height);
        self
    }
    pub fn on_select_all(mut self, change: impl Fn(bool, &mut Window, &mut App) + 'static) -> Self {
        self.select_all = Some(Rc::new(change));
        self
    }
    pub fn track(mut self, handle: &maui::ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
    fn page(self, first: usize, count: usize, t: Theme) -> impl IntoElement {
        let c = t.colors;
        let header_bg = t.tables.header.unwrap_or(c.surface_container_low);
        let keys = self.source.clone();
        let loading = self.source.loading();
        let checkboxes = self.select_all.is_some() && self.select.is_some();
        let counts = self.source.selection_counts();
        let height = self
            .height
            .or(t.tables.row_height)
            .unwrap_or(52.)
            .max(t.typography.body_medium.line_height + 12.);
        let mut widths = self
            .columns
            .iter()
            .map(|col| px(col.width))
            .collect::<Vec<_>>();
        if checkboxes {
            widths.insert(0, px(56.));
        }
        let column_count = widths.len();
        let row_count = self.source.row_count().saturating_add(1);
        let grid = ui::VirtualGrid::new(
            "cells",
            count.saturating_add(1),
            px(height),
            widths,
            move |r, i, w, cx| {
                if checkboxes && i == 0 {
                    let el = if r == 0 {
                        let change = self.select_all.clone().unwrap();
                        let (selected, total) = counts.unwrap_or_default();
                        let mut all = Checkbox::new(
                            "all",
                            MaterialStrings::current(w, cx).select_all,
                            total > 0 && selected == total,
                            move |_, w, cx| change(selected != total, w, cx),
                        )
                        .disabled(total == 0);
                        if selected > 0 && selected < total {
                            all = all.indeterminate()
                        }
                        all
                    } else {
                        let row = first + r - 1;
                        let change = self.select.clone().unwrap();
                        Checkbox::new(
                            "select",
                            format!("{}", row + 1),
                            self.source.selected(row),
                            move |_, w, cx| change(row, w, cx),
                        )
                        .disabled(!self.source.selectable(row))
                    };
                    return center()
                        .size_full()
                        .child(el.hide_label())
                        .into_any_element();
                }
                let column = i;
                let i = i - usize::from(checkboxes);
                let col = &self.columns[i];
                let label = col.label.clone();
                let chosen = r > 0 && self.source.selected(first + r - 1);
                let mut child = if r == 0 {
                    let current = self.order.filter(|(j, _)| *j == i).map(|(_, asc)| asc);
                    let next_ascending = current != Some(true);
                    let header = if let Some(sort) = col.sort.clone() {
                        target(
                            ui::pressable(
                                "header",
                                Role::ColumnHeader,
                                label.clone(),
                                false,
                                move |_, w, cx| sort(next_ascending, w, cx),
                            ),
                            c.on_surface,
                            header_bg,
                            false,
                            t,
                        )
                    } else {
                        div()
                            .id("header")
                            .role(Role::ColumnHeader)
                            .aria_label(label.clone())
                            .bg(header_bg)
                    };
                    let visible = t.motion.state(("sorted", i), current.is_some(), w, cx);
                    let direction = t
                        .motion
                        .state(("ascending", i), current == Some(true), w, cx);
                    header
                        .type_style(t.typography.title_small)
                        .child(div().truncate().child(label))
                        .when_some(current, |el, ascending| {
                            use maui::accesskit::SortDirection;
                            el.aria_sort_direction(if ascending {
                                SortDirection::Ascending
                            } else {
                                SortDirection::Descending
                            })
                        })
                        .when(visible > 0., |el| {
                            el.child(
                                div()
                                    .flex_none()
                                    .opacity(visible)
                                    .w(px(24. * visible))
                                    .overflow_hidden()
                                    .child(icon_pair(
                                        Icon::Down.into_any_element(),
                                        Icon::Up.into_any_element(),
                                        24.,
                                        direction,
                                    )),
                            )
                        })
                } else {
                    let row = first + r - 1;
                    let amount = w.with_id(self.source.row_key(row), |w| {
                        t.motion.state(("selected", i), chosen, w, cx)
                    });
                    let bg = mix_color(
                        c.surface,
                        t.tables.selected.unwrap_or(c.secondary_container),
                        amount,
                    );
                    let cell = if let Some(select) =
                        self.select.clone().filter(|_| self.source.selectable(row))
                    {
                        target(
                            ui::pressable("cell", Role::GridCell, label, false, move |_, w, cx| {
                                select(row, w, cx)
                            }),
                            c.on_surface,
                            bg,
                            false,
                            t,
                        )
                    } else {
                        div().id("cell").role(Role::Cell).bg(bg)
                    };
                    cell.aria_selected(chosen)
                        .type_style(t.typography.body_medium)
                        .child(self.source.cell(row, i, w, cx))
                };
                if col.numeric {
                    child = child.justify_end()
                }
                child
                    .aria_row_index(if r == 0 { 0 } else { first + r })
                    .aria_column_index(column)
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(12.))
                    .size_full()
                    .border_0()
                    .border_b_1()
                    .border_color(c.outline_variant)
                    .focus_visible(|s| s.border_2().border_color(c.primary))
                    .into_any_element()
            },
        )
        .row_key(move |r| {
            if r == 0 {
                "head".into()
            } else {
                (keys.row_key(first + r - 1), "row").into()
            }
        })
        .keyboard_navigation(true);
        let grid = if let Some(handle) = self.handle {
            grid.track(&handle)
        } else {
            grid
        };
        div()
            .id(self.id)
            .role(Role::Table)
            .aria_row_count(row_count)
            .aria_column_count(column_count)
            .size_full()
            .text_color(c.on_surface)
            .when(loading, |el| {
                el.child(ProgressIndicator::new("loading", "", None))
            })
            .child(grid)
    }
}
impl RenderOnce for DataTable {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let count = self.source.row_count();
        self.page(0, count, Theme::current(w, cx))
    }
}

/// A controlled, zero-based page index. Changing pages preserves the same
/// data source and passes absolute row indices to cell and selection handlers.
#[derive(maui::IntoElement)]
pub struct PaginatedDataTable {
    table: DataTable,
    sizes: Option<(Vec<usize>, Change<usize>)>,
    ends: bool,
    per_page: usize,
    page: usize,
    change: Change<usize>,
}
impl PaginatedDataTable {
    pub fn first_last(mut self, visible: bool) -> Self {
        self.ends = visible;
        self
    }
    pub fn page_sizes(
        mut self,
        choices: impl IntoIterator<Item = usize>,
        update: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut sizes: Vec<_> = choices.into_iter().filter(|v| *v > 0).collect();
        sizes.push(self.per_page);
        sizes.sort_unstable();
        sizes.dedup();
        self.sizes = Some((sizes, Rc::new(update)));
        self
    }
    pub fn new(
        table: DataTable,
        per_page: usize,
        page: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            table,
            sizes: None,
            ends: false,
            per_page: per_page.max(1),
            page,
            change: Rc::new(change),
        }
    }
}
impl RenderOnce for PaginatedDataTable {
    fn render(mut self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let strings = *MaterialStrings::current(w, cx);
        let rtl = w.system_preferences().right_to_left;
        let total = self.table.source.row_count();
        let last = total.saturating_sub(1) / self.per_page;
        let page = self.page.min(last);
        let start = page * self.per_page;
        let count = (total - start).min(self.per_page);
        let prev = self.change.clone();
        let first_page = prev.clone();
        let last_page = prev.clone();
        let id = self.table.id.clone();
        // The same viewport is reused across pages. Keep horizontal alignment
        // but always start a new page at its header.
        let position = (page, self.per_page);
        let scroll = w.use_keyed_state((id.clone(), "page-scroll"), cx, |_, _| {
            (position, maui::ScrollHandle::new())
        });
        let handle = self
            .table
            .handle
            .get_or_insert_with(|| scroll.read(cx).1.clone());
        if scroll.read(cx).0 != position {
            handle.set_offset(maui::point(handle.offset().x, px(0.)));
            scroll.update(cx, |s, _| s.0 = position);
        }
        column()
            .id((id, "pagination"))
            .size_full()
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .child(self.table.page(start, count, t)),
            )
            .child(
                row()
                    .justify_end()
                    .flex_wrap()
                    .when_some(self.sizes, |el, (choices, update)| {
                        el.child(
                            div().w(px(140.)).child(DropdownMenu::entries(
                                "page-size",
                                strings.rows_per_page,
                                choices
                                    .into_iter()
                                    .map(|n| MenuEntry::new(n, n.to_string())),
                                Some(self.per_page),
                                move |n, w, cx| update(n, w, cx),
                            )),
                        )
                    })
                    .when(self.ends, |el| {
                        el.child(
                            Button::new("first", "1")
                                .style(ButtonStyle::Text)
                                .disabled(page == 0)
                                .on_click(move |_, w, cx| first_page(0, w, cx)),
                        )
                    })
                    .gap(px(8.))
                    .type_style(t.typography.body_small)
                    .child(format!(
                        "{}–{} / {total}",
                        (start + 1).min(total),
                        start + count
                    ))
                    .child(
                        IconButton::new(
                            "previous",
                            strings.previous_item,
                            if rtl { Icon::Next } else { Icon::Back },
                        )
                        .disabled(page == 0)
                        .on_click(move |_, w, cx| prev(page.saturating_sub(1), w, cx)),
                    )
                    .child(
                        IconButton::new(
                            "next",
                            strings.next_item,
                            if rtl { Icon::Back } else { Icon::Next },
                        )
                        .disabled(page >= last)
                        .on_click(move |_, w, cx| (self.change)(page + 1, w, cx)),
                    )
                    .when(self.ends, |el| {
                        el.child(
                            Button::new("last", (last + 1).to_string())
                                .style(ButtonStyle::Text)
                                .disabled(page >= last)
                                .on_click(move |_, w, cx| last_page(last, w, cx)),
                        )
                    }),
            )
    }
}
