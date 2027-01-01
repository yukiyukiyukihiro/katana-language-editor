#![cfg(test)]

use super::TestResult;

pub(super) fn menu_close_center(output: &egui::FullOutput) -> TestResult<egui::Pos2> {
    menu_button_center(output, "Close", "a.md")
}

pub(super) fn same_button_ids(
    first: &egui::FullOutput,
    second: &egui::FullOutput,
    name: &str,
) -> TestResult<bool> {
    let ids = |output: &egui::FullOutput| -> TestResult<Vec<_>> {
        let tree = output
            .platform_output
            .accesskit_update
            .as_ref()
            .ok_or("missing AX tree")?;
        Ok(tree
            .nodes
            .iter()
            .filter(|(_, node)| {
                node.role() == egui::accesskit::Role::Button
                    && super::super::ax_diagnostic::node_label(node) == Some(name)
            })
            .map(|(id, _)| *id)
            .collect())
    };
    Ok(ids(first)? == ids(second)?)
}

pub(in crate::workspace_owner::projection::tabs::tests) fn menu_button_center(
    output: &egui::FullOutput,
    label: &str,
    tab_label: &str,
) -> TestResult<egui::Pos2> {
    menu_button_center_with_anchor_role(output, label, tab_label, egui::accesskit::Role::Label)
}

pub(in crate::workspace_owner::projection::tabs::tests) fn menu_button_center_with_anchor_role(
    output: &egui::FullOutput,
    label: &str,
    tab_label: &str,
    anchor_role: egui::accesskit::Role,
) -> TestResult<egui::Pos2> {
    let tree: &egui::accesskit::TreeUpdate = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or("missing AX tree")?;
    menu_button_center_in_tree(tree, label, tab_bottom(tree, tab_label, anchor_role)?)
}

fn menu_button_center_in_tree(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
    bottom: f64,
) -> TestResult<egui::Pos2> {
    /* WHY: strip内controlと同名のmenu項目は、実anchorの下にある一意なAX boundsで区別する。 */
    let mut matches = tree
        .nodes
        .iter()
        .filter_map(|(_, node)| {
            (node.role() == egui::accesskit::Role::Button && node.label() == Some(label))
                .then(|| node.bounds())
                .flatten()
        })
        .filter(|rect| rect.y0 >= bottom);
    let rect = matches.next().ok_or("menu button missing")?;
    assert!(
        matches.next().is_none(),
        "menu button must be unique below its anchor"
    );
    Ok(center(rect))
}

fn tab_bottom(
    tree: &egui::accesskit::TreeUpdate,
    label: &str,
    role: egui::accesskit::Role,
) -> TestResult<f64> {
    let mut matches = tree.nodes.iter().filter_map(|(_, node)| {
        (node.role() == role && node.label() == Some(label))
            .then(|| node.bounds())
            .flatten()
    });
    let bounds = matches.next().ok_or("menu anchor missing")?;
    assert!(matches.next().is_none(), "menu anchor must be unique");
    assert_bounds(bounds);
    Ok(bounds.y1)
}

fn center(rect: egui::accesskit::Rect) -> egui::Pos2 {
    assert_bounds(rect);
    egui::Pos2::new(
        ((rect.x0 + rect.x1) / 2.0) as f32,
        ((rect.y0 + rect.y1) / 2.0) as f32,
    )
}

fn assert_bounds(rect: egui::accesskit::Rect) {
    assert!(
        [rect.x0, rect.y0, rect.x1, rect.y1]
            .iter()
            .all(|value| value.is_finite())
    );
    assert!(rect.x0 < rect.x1 && rect.y0 < rect.y1);
}
