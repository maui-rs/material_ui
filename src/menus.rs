use super::*;
use maui::{Entity, Keystroke, ScrollHandle, point};

/// Imperative access to the current menu. Keep one controller per anchor.
#[derive(Clone, Default)]
pub struct MenuController(Rc<std::cell::RefCell<Option<Change<bool>>>>);
impl MenuController {
    pub(crate) fn bind(&self, change: impl Fn(bool, &mut Window, &mut App) + 'static) {
        *self.0.borrow_mut() = Some(Rc::new(change))
    }
    fn set(&self, open: bool, w: &mut Window, cx: &mut App) {
        let handler = self.0.borrow().clone();
        if let Some(handler) = handler {
            handler(open, w, cx)
        }
    }
    pub fn open(&self, w: &mut Window, cx: &mut App) {
        self.set(true, w, cx)
    }
    pub fn close(&self, w: &mut Window, cx: &mut App) {
        self.set(false, w, cx)
    }
}

/// A command, including its accessible name and optional key binding.
#[derive(Clone)]
pub struct MenuItem {
    label: SharedString,
    icon: Option<Icon>,
    disabled: bool,
    checked: Option<(Role, bool)>,
    mnemonic: Option<char>,
    shortcut: Option<(Keystroke, SharedString)>,
    action: Option<WindowCallback>,
    children: Rc<[MenuItem]>,
}
impl MenuItem {
    pub fn checkbox(
        label: impl Into<SharedString>,
        checked: bool,
        change: impl Fn(bool, &mut Window, &mut App) + 'static,
    ) -> Self {
        let mut item = Self::new(label, move |w, cx| change(!checked, w, cx));
        item.checked = Some((Role::MenuItemCheckBox, checked));
        item
    }
    pub fn radio(
        label: impl Into<SharedString>,
        selected: bool,
        choose: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        let mut item = Self::new(label, choose);
        item.checked = Some((Role::MenuItemRadio, selected));
        item
    }
    pub fn mnemonic(mut self, key: char) -> Self {
        self.mnemonic = Some(key.to_ascii_lowercase());
        self
    }
    pub fn new(
        label: impl Into<SharedString>,
        action: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            icon: None,
            disabled: false,
            checked: None,
            mnemonic: None,
            shortcut: None,
            action: Some(Rc::new(action)),
            children: Rc::from([]),
        }
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.disabled = value;
        self
    }
    /// Keystrokes use MAUI syntax, for example "ctrl-s". Active in the focused menu.
    pub fn shortcut(mut self, key: &'static str) -> Self {
        self.shortcut = Some((
            Keystroke::parse(key).expect("invalid menu shortcut"),
            key.replace('-', "+").into(),
        ));
        self
    }
}
pub struct SubmenuButton(MenuItem);
impl SubmenuButton {
    pub fn new(
        label: impl Into<SharedString>,
        children: impl IntoIterator<Item = MenuItem>,
    ) -> Self {
        let children = children.into_iter().collect::<Vec<_>>();
        Self(MenuItem {
            label: label.into(),
            icon: None,
            disabled: children.iter().all(|item| item.disabled),
            checked: None,
            mnemonic: None,
            shortcut: None,
            action: None,
            children: children.into(),
        })
    }
    pub fn disabled(mut self, value: bool) -> Self {
        self.0.disabled = value || self.0.children.iter().all(|item| item.disabled);
        self
    }
    pub fn icon(mut self, icon: Icon) -> Self {
        self.0.icon = Some(icon);
        self
    }
}
impl From<SubmenuButton> for MenuItem {
    fn from(sub: SubmenuButton) -> Self {
        sub.0
    }
}

#[derive(Clone, Default)]
struct Level {
    index: usize,
    scroll: ScrollHandle,
}
#[derive(Clone, Default)]
struct Cursor(Vec<Level>, f32);
impl Cursor {
    fn jump(&mut self, depth: usize, index: usize) {
        self.0.truncate(depth + 1);
        if self.0.len() == depth {
            self.0.push(Level::default());
        }
        let Some(level) = self.0.get_mut(depth) else {
            return;
        };
        level.index = index;
        let y = index as f32 * self.1;
        let top = -f32::from(level.scroll.offset().y);
        let height = f32::from(level.scroll.bounds().size.height).max(self.1);
        level.scroll.set_offset(point(
            px(0.),
            px(-top.clamp((y + self.1 - height).max(0.), y)),
        ));
    }
    fn enter(&mut self, depth: usize, index: usize, item: &MenuItem) {
        self.jump(depth, index);
        if let Some(first) = item.children.iter().position(|c| !c.disabled) {
            self.jump(depth + 1, first);
        }
    }
    fn close(&mut self) {
        self.0.clear()
    }
    fn back(&mut self) {
        self.0.pop();
    }
}
fn activate(
    state: &Entity<Cursor>,
    item: &MenuItem,
    depth: usize,
    index: usize,
    w: &mut Window,
    cx: &mut App,
) {
    if item.disabled {
        return;
    }
    state.update(cx, |s, cx| {
        if item.action.is_some() {
            s.close()
        } else {
            s.enter(depth, index, item)
        }
        cx.notify();
    });
    if let Some(ref action) = item.action {
        action(w, cx)
    }
}

struct VisibleLevel {
    frame: SurfaceFrame,
    level: Level,
    parent: usize,
}

struct Panels<'a> {
    state: &'a Entity<Cursor>,
    levels: &'a [VisibleLevel],
    theme: Theme,
    width: f32,
    rtl: bool,
}
impl Panels<'_> {
    fn build(
        &self,
        depth: usize,
        items: &[MenuItem],
        label: SharedString,
        back: bool,
        w: &mut Window,
        cx: &App,
    ) -> ui::Dropdown {
        let t = self.theme;
        let c = t.colors;
        let VisibleLevel { frame, level, .. } = &self.levels[depth];
        let mut content = column()
            .id("commands")
            .role(Role::Menu)
            .aria_label(label.clone())
            .size_full()
            .rounded(px(t.corners.small))
            .bg(t.menus.background.unwrap_or(c.surface_container_high))
            .text_color(c.on_surface)
            .when(t.elevation, |el| el.shadow_md());
        if back {
            let cursor = self.state.clone();
            content = content.child(
                ui::pressable(
                    "parent",
                    Role::MenuItem,
                    label.clone(),
                    false,
                    move |_, _, cx| {
                        cursor.update(cx, |s, cx| {
                            s.back();
                            cx.notify()
                        })
                    },
                )
                .tab_stop(false)
                .flex()
                .items_center()
                .min_h(px(self.state.read(cx).1))
                .gap(px(8.))
                .px(px(12.))
                .child(if self.rtl { Icon::Next } else { Icon::Back })
                .child(label),
            );
        }
        let mut body = column()
            .id("rows")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&level.scroll);
        for (i, item) in items.iter().enumerate() {
            let cursor = self.state.clone();
            let callback = item.clone();
            let selected = level.index == i;
            let child = self
                .levels
                .get(depth + 1)
                .filter(|child| child.parent == i && !item.children.is_empty());
            let expanded = child.is_some_and(|child| !child.frame.exiting);
            let button = ui::pressable(
                i,
                item.checked.map_or(Role::MenuItem, |v| v.0),
                item.label.clone(),
                item.disabled,
                move |_, w, cx| activate(&cursor, &callback, depth, i, w, cx),
            );
            let active = w.with_id(depth, |w| {
                t.motion.state(("menu-highlight", i), selected, w, cx)
            });
            let bg = t
                .menus
                .selected
                .unwrap_or(c.secondary_container)
                .opacity(active);
            let fg = mix_color(c.on_surface, c.on_secondary_container, active);
            let hover = self.state.clone();
            let submenu = !item.children.is_empty();
            let first = item.children.iter().position(|c| !c.disabled);
            let width = self.width;
            let mut button = target(button, fg, bg, item.disabled, t)
                .relative()
                .tab_stop(false)
                .flex()
                .items_center()
                .h(px(self.state.read(cx).1))
                .flex_none()
                .px(px(12.))
                .gap(px(8.))
                .aria_selected(selected)
                .when_some(item.checked, |el, (_, checked)| {
                    el.aria_toggled(if checked {
                        maui::Toggled::True
                    } else {
                        maui::Toggled::False
                    })
                    .child(
                        center()
                            .size(px(20.))
                            .when(checked, |el| el.child(Icon::Check)),
                    )
                })
                .on_mouse_down(maui::MouseButton::Left, |_, w, _| w.prevent_default())
                .when(!item.disabled, |el| {
                    el.on_hover(move |inside, w, cx| {
                        if !inside || w.last_input_was_touch() {
                            return;
                        }
                        // On small windows a tap replaces the current panel.
                        // A hover must never replace the target under the pointer.
                        let first = first.filter(|_| {
                            f32::from(w.fully_visible_bounds().size.width)
                                >= width * (depth + 2) as f32
                        });
                        let s = hover.read(cx);
                        if s.0.get(depth).is_some_and(|level| level.index == i)
                            && (first.is_none() || s.0.len() > depth + 1)
                        {
                            return;
                        }
                        hover.update(cx, |s, cx| {
                            s.jump(depth, i);
                            if let Some(first) = first {
                                s.jump(depth + 1, first);
                            }
                            cx.notify()
                        })
                    })
                })
                .children(item.icon)
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .child(item.label.clone()),
                )
                .when_some(item.shortcut.as_ref(), |el, (_, key)| {
                    el.child(
                        div()
                            .type_style(t.typography.label_small)
                            .child(key.clone()),
                    )
                })
                .when(submenu, |el| {
                    el.aria_expanded(expanded)
                        .child(if self.rtl { Icon::Back } else { Icon::Next })
                });
            if let Some(child) = child {
                button = button.child(
                    child.frame.content(
                        self.build(depth + 1, &item.children, item.label.clone(), false, w, cx)
                            .submenu(true),
                    ),
                );
            }
            body = body.child(button);
        }
        let height = self.state.read(cx).1 * (items.len() + usize::from(back)) as f32;
        ui::dropdown(
            px(height.min(396.)),
            content.opacity(frame.progress).child(body),
        )
        .width(px(self.width))
    }
}

#[derive(maui::IntoElement)]
pub struct MenuAnchor {
    id: ElementId,
    label: SharedString,
    controller: Option<MenuController>,
    items: Vec<MenuItem>,
    content: Option<AnyElement>,
    width: f32,
}
impl MenuAnchor {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            controller: None,
            items: vec![],
            content: None,
            width: 248.,
        }
    }
    pub fn controller(mut self, c: &MenuController) -> Self {
        self.controller = Some(c.clone());
        self
    }
    pub fn item(mut self, item: impl Into<MenuItem>) -> Self {
        self.items.push(item.into());
        self
    }
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }
    pub fn width(mut self, width: f32) -> Self {
        self.width = width.max(96.);
        self
    }
}
impl RenderOnce for MenuAnchor {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let t = Theme::current(w, cx);
        let c = t.colors;
        let state = w.use_keyed_state((self.id.clone(), "menu"), cx, |_, _| Cursor::default());
        state.update(cx, |s, _| {
            s.1 = t
                .menus
                .row_height
                .unwrap_or(44.)
                .max(t.typography.label_large.line_height + 12.)
        });
        let mut levels = state.read(cx).0.clone();
        let mut branches = vec![(&self.items[..], self.label.clone())];
        let mut depth = 0;
        while let Some(level) = levels.get_mut(depth) {
            let items = branches[depth].0;
            if items.get(level.index).is_none_or(|it| it.disabled) {
                if let Some(i) = items.iter().position(|it| !it.disabled) {
                    level.index = i;
                    depth += 1;
                }
                break;
            }
            let item = &items[level.index];
            depth += 1;
            if item.children.is_empty() {
                break;
            }
            branches.push((&item.children, item.label.clone()));
        }
        levels.truncate(depth);
        if !levels
            .iter()
            .map(|l| l.index)
            .eq(state.read(cx).0.iter().map(|l| l.index))
        {
            state.update(cx, |s, _| s.0 = levels.clone())
        }
        let depth = levels.len().saturating_sub(1);
        let index = levels.last().map(|l| l.index);
        let first = self.items.iter().position(|i| !i.disabled);
        let open = index.is_some();
        let handle = w
            .use_keyed_state((self.id.clone(), "menu-focus"), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        if let Some(controller) = self.controller {
            let weak = state.downgrade();
            let handle = handle.clone();
            controller.bind(move |open, w, cx| {
                let _ = weak.update(cx, |s, cx| {
                    if let Some(index) = first.filter(|_| open) {
                        handle.focus(w, cx);
                        s.jump(0, index)
                    } else {
                        s.close()
                    }
                    cx.notify()
                });
            });
        }
        // Each depth can close independently. Remember which row owned the
        // submenu even when the keyboard moves back to its parent.
        let displayed: Vec<_> = w.with_id(self.id.clone(), |w| {
            (0usize..)
                .map_while(|i| {
                    let current = levels.get(i).map(|level| {
                        let parent = i.checked_sub(1).map_or(0, |i| levels[i].index);
                        (level.clone(), parent)
                    });
                    t.motion
                        .popup(("panel", i), current, w, cx)
                        .map(|(frame, (level, parent))| VisibleLevel {
                            frame,
                            level,
                            parent,
                        })
                })
                .collect()
        });
        let rtl = w.system_preferences().right_to_left;
        let trigger = state.clone();
        let mut anchor = target(
            ui::pressable(
                self.id.clone(),
                Role::Button,
                self.label.clone(),
                first.is_none(),
                move |_, _, cx| {
                    trigger.update(cx, |s, cx| {
                        if open {
                            s.close()
                        } else if let Some(first) = first {
                            s.jump(0, first)
                        }
                        cx.notify()
                    })
                },
            ),
            c.on_surface,
            maui::transparent_black(),
            first.is_none(),
            t,
        )
        .relative()
        .rounded(px(t.corners.small))
        .flex()
        .items_center()
        .min_h(px(44.))
        .px(px(12.))
        .when(first.is_some(), |el| el.track_focus(&handle))
        .aria_expanded(open)
        .child(
            self.content
                .unwrap_or_else(|| self.label.clone().into_any_element()),
        );
        if !displayed.is_empty() {
            let dismiss = state.clone();
            let fit =
                (f32::from(w.fully_visible_bounds().size.width) / self.width).floor() as usize;
            let start = displayed.len().saturating_sub(fit.max(1));
            // The active keyboard path can be shorter during an exit.
            let mut branch = branches[0].clone();
            for panel in displayed.iter().take(start + 1).skip(1) {
                let Some(item) = branch.0.get(panel.parent) else {
                    break;
                };
                branch = (&item.children, item.label.clone());
            }
            let panels = Panels {
                state: &state,
                levels: &displayed,
                theme: t,
                width: self.width,
                rtl,
            };
            let panel = w.with_id(self.id, |w| {
                panels.build(start, branch.0, branch.1, start > 0, w, cx)
            });
            anchor = anchor.child(displayed[start].frame.content(panel.on_dismiss(
                move |_, cx| {
                    dismiss.update(cx, |s, cx| {
                        s.close();
                        cx.notify()
                    })
                },
            )));
        }
        let items = branches[depth].0.to_vec();
        anchor.capture_key_down(move |e, w, cx| {
            let k = &e.keystroke;
            let key = k.key.as_str();
            if let Some((i, item)) = items.iter().enumerate().find(|(_, it)| {
                !it.disabled
                    && ((open
                        && !k.modifiers.modified()
                        && it
                            .mnemonic
                            .is_some_and(|m| key.eq_ignore_ascii_case(&m.to_string())))
                        || it
                            .shortcut
                            .as_ref()
                            .is_some_and(|(s, _)| s.modifiers == k.modifiers && s.key == k.key))
            }) {
                activate(&state, item, depth, i, w, cx);
            } else if key == "tab" && open {
                state.update(cx, |s, cx| {
                    s.close();
                    cx.notify()
                });
                return;
            } else if !k.modifiers.modified() && matches!(key, "down" | "up" | "home" | "end") {
                let reverse = matches!(key, "up" | "end");
                let n = items.len();
                let start = index
                    .filter(|_| matches!(key, "up" | "down"))
                    .unwrap_or(if reverse { 0 } else { n.saturating_sub(1) });
                if let Some(i) = (1..=n)
                    .map(|d| {
                        if reverse {
                            (start + n - d) % n
                        } else {
                            (start + d) % n
                        }
                    })
                    .find(|i| !items[*i].disabled)
                {
                    state.update(cx, |s, cx| {
                        s.jump(depth, i);
                        cx.notify()
                    });
                }
            } else if let Some(i) = index {
                if key == "escape" || key == if rtl { "right" } else { "left" } {
                    state.update(cx, |s, cx| {
                        s.back();
                        cx.notify()
                    })
                } else if matches!(key, "enter" | "space")
                    || (key == if rtl { "left" } else { "right" } && !items[i].children.is_empty())
                {
                    activate(&state, &items[i], depth, i, w, cx)
                } else {
                    return;
                }
            } else {
                return;
            }
            w.prevent_default();
            cx.stop_propagation()
        })
    }
}

#[derive(maui::IntoElement)]
pub struct MenuBar {
    id: ElementId,
    children: Vec<AnyElement>,
}
parent!(MenuBar);
impl MenuBar {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            children: vec![],
        }
    }
}
impl RenderOnce for MenuBar {
    fn render(self, w: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = w.system_preferences().right_to_left;
        row()
            .id(self.id)
            .role(Role::MenuBar)
            .flex_wrap()
            .bg(Theme::current(w, cx).colors.surface_container)
            .on_key_down(move |e, w, cx| {
                let key = e.keystroke.key.as_str();
                if matches!(key, "left" | "right") {
                    if (key == "right") != rtl {
                        w.focus_next(cx)
                    } else {
                        w.focus_prev(cx)
                    }
                    w.prevent_default();
                    cx.stop_propagation()
                }
            })
            .children(self.children)
    }
}
