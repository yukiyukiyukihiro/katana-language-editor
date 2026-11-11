use super::TestResult;
use egui::accesskit::{Rect as AxRect, Role, TreeUpdate};
use katana_ui_core::egui::text_command_surface::TabStripProjection;
use std::collections::{BTreeMap, BTreeSet};

#[path = "public_tab_root/frame.rs"]
mod frame;

const WIDTH: f64 = 1280.0;
const HEIGHT: f64 = 720.0;

fn rendered_order(projection: TabStripProjection, expected: &[&str]) -> TestResult<Vec<String>> {
    let update = frame::render(projection)?;
    rendered_order_from_update(&update, expected)
}

fn rendered_order_from_update(update: &TreeUpdate, expected: &[&str]) -> TestResult<Vec<String>> {
    let observed = button_observations(update, expected)?;
    Ok(ordered_labels(observed))
}

fn button_observations(
    update: &TreeUpdate,
    expected: &[&str],
) -> TestResult<Vec<(String, AxRect)>> {
    let mut observed = Vec::new();
    let mut labels = BTreeSet::new();
    for (_, node) in &update.nodes {
        if node.role() == Role::Button {
            observed.push(button_observation(node, &mut labels)?);
        }
    }
    assert_eq!(labels, expected.iter().copied().collect::<BTreeSet<_>>());
    Ok(observed)
}

fn button_observation<'a>(
    node: &'a egui::accesskit::Node,
    labels: &mut BTreeSet<&'a str>,
) -> TestResult<(String, AxRect)> {
    let label = node.label().ok_or("unlabelled root button")?;
    assert!(labels.insert(label), "duplicate label: {label}");
    assert!(!node.is_hidden(), "hidden label: {label}");
    let bounds = button_bounds(node, label)?;
    Ok((label.to_owned(), bounds))
}

fn button_bounds(node: &egui::accesskit::Node, label: &str) -> TestResult<AxRect> {
    let bounds = node.bounds().ok_or("missing button bounds")?;
    assert!(
        [bounds.x0, bounds.y0, bounds.x1, bounds.y1]
            .into_iter()
            .all(f64::is_finite),
        "nonfinite bounds: {label}"
    );
    assert!(
        bounds.x0 < bounds.x1 && bounds.y0 < bounds.y1,
        "empty bounds: {label}"
    );
    assert!(
        bounds.x0 >= 0.0 && bounds.y0 >= 0.0 && bounds.x1 <= WIDTH && bounds.y1 <= HEIGHT,
        "offscreen bounds: {label}"
    );
    Ok(bounds)
}

fn ordered_labels(mut observed: Vec<(String, AxRect)>) -> Vec<String> {
    assert_common_row(&observed);
    observed.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
    assert_no_horizontal_overlap(&observed);
    observed.into_iter().map(|(label, _)| label).collect()
}

fn ordered_labels_with_occurrences(
    update: &TreeUpdate,
    expected: &[&str],
) -> TestResult<Vec<String>> {
    let mut observed = Vec::new();
    let mut node_ids = BTreeSet::new();
    let mut multiplicities = BTreeMap::new();
    for (node_id, node) in &update.nodes {
        if node.role() != Role::Button {
            continue;
        }
        let label = node.label().ok_or("unlabelled root button")?;
        assert!(!node.is_hidden(), "hidden label: {label}");
        assert!(node_ids.insert(node_id), "duplicate AccessKit node ID");
        *multiplicities.entry(label).or_insert(0usize) += 1;
        observed.push((label.to_owned(), button_bounds(node, label)?));
    }

    let expected_multiplicities = expected.iter().fold(BTreeMap::new(), |mut counts, label| {
        *counts.entry(*label).or_insert(0usize) += 1;
        counts
    });
    assert_eq!(multiplicities, expected_multiplicities);

    assert_common_row(&observed);
    observed.sort_by(|a, b| a.1.x0.total_cmp(&b.1.x0));
    assert_no_horizontal_overlap(&observed);
    Ok(observed.into_iter().map(|(label, _)| label).collect())
}

fn assert_common_row(observed: &[(String, AxRect)]) {
    let row_top = observed
        .iter()
        .map(|(_, bounds)| bounds.y0)
        .fold(f64::NEG_INFINITY, f64::max);
    let row_bottom = observed
        .iter()
        .map(|(_, bounds)| bounds.y1)
        .fold(f64::INFINITY, f64::min);
    assert!(row_top < row_bottom, "items are not on one common row");
}

fn assert_no_horizontal_overlap(observed: &[(String, AxRect)]) {
    for pair in observed.windows(2) {
        assert!(
            pair[0].1.x1 <= pair[1].1.x0,
            "overlapping horizontal bounds"
        );
    }
}

#[test]
fn public_tab_root_tab_only_preserves_order() -> TestResult {
    let expected = ["Pinned", "Member", "Tail"];
    assert_eq!(
        rendered_order(frame::tab_only_projection(), &expected)?,
        expected
    );
    Ok(())
}

#[test]
fn public_tab_root_preserves_pinned_group_member_tail_order() -> TestResult {
    // 固定KatanA 4f6a6287c650a38633c7baeb544a92e739c68567の順序を維持する。
    let expected = ["Pinned", "Group", "Member", "Tail"];
    assert_eq!(
        rendered_order(frame::grouped_projection(), &expected)?,
        expected
    );
    Ok(())
}

#[test]
fn public_tab_root_preserves_empty_group_and_repeated_document_occurrences() -> TestResult {
    let expected = [
        "Pinned",
        "First group",
        "Repeated",
        "Empty group",
        "Second group",
        "Repeated",
        "Tail",
    ];
    let update = frame::render(frame::repeated_document_across_groups_projection())?;
    assert_eq!(
        ordered_labels_with_occurrences(&update, &expected)?,
        expected
    );
    Ok(())
}
