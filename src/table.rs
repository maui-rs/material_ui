use super::*;

/// Content is requested only for visible cells. Keep sort order and selected
/// row keys in the source so pagination and sorting can share a single model.
pub trait DataTableSource: 'static {
    fn row_count(&self) -> usize;
    fn cell(&self, row: usize, column: usize, w: &mut Window, cx: &mut App) -> AnyElement;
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
    pub fn track(mut self, handle: &maui::ScrollHandle) -> Self {
        self.handle = Some(handle.clone());
        self
    }
    fn page(self, first: usize, count: usize, t: Theme) -> impl IntoElement {
        let c = t.colors;
        let widths = self
            .columns
            .iter()
            .map(|col| px(col.width))
            .collect::<Vec<_>>();
        let column_count = widths.len();
        let row_count = self.source.row_count().saturating_add(1);
        let grid = ui::VirtualGrid::new(
            "cells",
            count.saturating_add(1),
            px(52.),
            widths,
            move |r, i, w, cx| {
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
                            c.surface_container_low,
                            false,
                            t,
                        )
                    } else {
                        div()
                            .id("header")
                            .role(Role::ColumnHeader)
                            .aria_label(label.clone())
                            .bg(c.surface_container_low)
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
                    let amount = w.with_id(row, |w| t.motion.state(("selected", i), chosen, w, cx));
                    let bg = mix_color(c.surface, c.secondary_container, amount);
                    let cell = if let Some(select) = self.select.clone() {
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
                    .aria_column_index(i)
                    .flex()
                    .items_center()
                    .gap(px(4.))
                    .px(px(12.))
                    .size_full()
                    .border_0()
                    .border_b_1()
                    .border_color(c.outline_variant)
                    .focus_visible(|s| s.border_2().border_color(c.primary))
            },
        );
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
    per_page: usize,
    page: usize,
    change: Change<usize>,
}
impl PaginatedDataTable {
    pub fn new(
        table: DataTable,
        per_page: usize,
        page: usize,
        change: impl Fn(usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            table,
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
                    ),
            )
    }
}
