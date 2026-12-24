use super::*;
use maui::{
    TestAppContext, VisualTestContext,
    accesskit::{Action, NodeId},
    size,
};

fn node(cx: &mut VisualTestContext, label: &str) -> NodeId {
    cx.update(|w, cx| {
        w.draw(cx).clear(cx);
        w.last_a11y_tree_update()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, n)| n.label() == Some(label))
            .unwrap_or_else(|| panic!("missing {label}"))
            .0
    })
}

fn activate(cx: &mut VisualTestContext, label: &str) {
    let id = node(cx, label);
    cx.simulate_accessibility_action(id, Action::Click, None);
    cx.run_until_parked();
}

fn assert_toggle(cx: &mut VisualTestContext, label: &str, expected: maui::Toggled) {
    let target = node(cx, label);
    cx.update(|w, _| {
        let tree = w.last_a11y_tree_update().unwrap();
        let item = &tree.nodes.iter().find(|(id, _)| *id == target).unwrap().1;
        assert_eq!(item.toggled(), Some(expected), "{label}");
    });
}

#[maui::test]
fn gallery_navigates_without_losing_choices(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Gallery::default());
    cx.simulate_resize(size(px(320.), px(820.)));
    cx.simulate_accessibility_activation();
    assert_toggle(cx, "Favorite", maui::Toggled::True);
    activate(cx, "Favorite");
    for (tab, title) in [
        ("Color", "Color scheme"),
        ("Typography", "Type scale"),
        ("Elevation", "Surface tint"),
    ] {
        activate(cx, tab);
        node(cx, title);
    }
    activate(cx, "Components");
    assert_toggle(cx, "Favorite", maui::Toggled::False);
    cx.update(|_, cx| {
        assert_eq!(root.read(cx).columns[0].children_count(), 6);
    });
    for (width, count) in [(760., 6), (1180., 3), (1520., 3), (390., 6)] {
        cx.simulate_resize(size(px(width), px(820.)));
        cx.run_until_parked();
        node(cx, "Gallery");
        cx.update(|_, cx| {
            let cols = &root.read(cx).columns;
            assert_eq!(cols[0].children_count(), count);
            if count == 3 {
                assert_eq!(cols[1].children_count(), 3);
            }
        });
    }
}

#[maui::test]
fn jump_menu_moves_the_target_column_and_picker_can_be_cancelled(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Gallery::default());
    cx.simulate_resize(size(px(1180.), px(860.)));
    cx.simulate_accessibility_activation();
    activate(cx, "Jump to group");
    activate(cx, "Selection");
    cx.update(|_, cx| {
        let cols = &root.read(cx).columns;
        assert_eq!(cols[0].offset().y, px(0.));
        assert!(cols[1].offset().y < px(0.));
    });
    activate(cx, "Feb 29, 2028");
    node(cx, "Select date");
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    node(cx, "Feb 29, 2028");
}

#[maui::test]
fn color_choice_survives_appearance_changes(cx: &mut TestAppContext) {
    let (root, cx) = cx.add_window_view(|_, _| Gallery::default());
    cx.update(|_, cx| Theme::light().install(cx));
    cx.simulate_accessibility_activation();
    activate(cx, "Choose seed color");
    activate(cx, "Teal");
    activate(cx, "Switch to dark mode");
    cx.update(|w, cx| {
        assert_eq!(root.read(cx).seed, 3);
        assert_eq!(
            Theme::current(w, cx).colors,
            Palette::new(rgb(0x009688)).resolve(true)
        );
    });
}

#[maui::test]
fn catalog_supports_submenus_checkboxes_and_nested_routes(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Gallery::default());
    cx.simulate_resize(size(px(390.), px(820.)));
    cx.simulate_accessibility_activation();
    activate(cx, "Jump to group");
    activate(cx, "Containment");
    activate(cx, "More components");
    activate(cx, "File");
    activate(cx, "Export");
    node(cx, "PNG");
    cx.simulate_keystrokes("escape escape");
    activate(cx, "Sync files");
    assert_toggle(cx, "Sync files", maui::Toggled::False);
    activate(cx, "About");
    activate(cx, "Licenses");
    cx.update(|w, _| assert_eq!(Navigator::depth(w), 2));
    cx.simulate_keystrokes("escape escape");
    cx.update(|w, _| assert_eq!(Navigator::depth(w), 1));
    activate(cx, "Back to gallery");
    node(cx, "Jump to group");
}
