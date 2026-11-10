#![cfg(test)]

use super::{group, paths, plan, resolve};

#[test]
fn noncontiguous_boundary_uses_next_visible_raw_index_and_first_group() {
    let docs = paths(&["a", "hidden", "b", "c"]);
    let groups = [group("first", &["a", "b"]), group("second", &["a", "b"])];
    assert_eq!(
        resolve(&docs, &groups, &[0, 2, 3], 3, 1, false),
        Ok(Some(plan(3, 2, Some("first"))))
    );
}

#[test]
fn duplicate_occurrences_and_same_paths_are_not_deduplicated() {
    let docs = paths(&["same", "same"]);
    assert_eq!(
        resolve(&docs, &[], &[0, 0, 1], 1, 1, false),
        Ok(Some(plan(1, 0, None)))
    );
}

#[test]
fn equal_paths_on_both_sides_of_a_boundary_select_the_matching_group() {
    let docs = paths(&["same", "same", "other"]);
    let groups = [group("g", &["same"])];
    assert_eq!(
        resolve(&docs, &groups, &[0, 1, 2], 2, 1, false),
        Ok(Some(plan(2, 1, Some("g"))))
    );
}

#[test]
fn strip_end_uses_document_length_instead_of_last_visible_index() {
    let docs = paths(&["a", "b", "hidden"]);
    assert_eq!(
        resolve(&docs, &[], &[0, 1], 0, 2, false),
        Ok(Some(plan(0, 3, None)))
    );
}

#[test]
fn adjacent_drop_in_same_group_or_without_any_group_is_no_change() {
    let docs = paths(&["a", "b"]);
    assert_eq!(resolve(&docs, &[], &[0, 1], 0, 1, false), Ok(None));
    assert_eq!(
        resolve(&docs, &[group("g", &["a", "b"])], &[0, 1], 0, 1, false),
        Ok(None)
    );
}

#[test]
fn physical_no_move_can_add_membership_at_a_nonmonotonic_visible_boundary() {
    let docs = paths(&["a", "b", "c"]);
    assert_eq!(
        resolve(&docs, &[group("g", &["b", "c"])], &[0, 2, 1], 0, 2, false),
        Ok(Some(plan(0, 0, Some("g"))))
    );
}

#[test]
fn same_position_only_removes_membership_when_one_exists() {
    let docs = paths(&["a", "b"]);
    assert_eq!(resolve(&docs, &[], &[0, 1], 0, 0, false), Ok(None));
    assert_eq!(
        resolve(&docs, &[group("g", &["a"])], &[0, 1], 0, 0, false),
        Ok(Some(plan(0, 0, None)))
    );
}

#[test]
fn virtual_source_detaches_but_does_not_force_a_redundant_reorder() {
    let docs = paths(&["a", "b"]);
    assert_eq!(
        resolve(&docs, &[], &[0, 1], 1, 0, true),
        Ok(Some(plan(1, 0, None)))
    );
    assert_eq!(resolve(&docs, &[], &[0, 1], 0, 1, true), Ok(None));
    assert_eq!(
        resolve(&docs, &[group("g", &["a", "b"])], &[0, 1], 0, 1, true),
        Ok(Some(plan(0, 0, None)))
    );
}

#[test]
fn duplicate_group_id_membership_uses_first_match_like_the_reference() {
    let docs = paths(&["a", "b"]);
    let groups = [group("g", &["other"]), group("g", &["a", "b"])];
    assert_eq!(
        resolve(&docs, &groups, &[0, 1], 0, 1, false),
        Ok(Some(plan(0, 0, Some("g"))))
    );
}

#[test]
fn empty_visible_candidates_do_not_produce_a_plan() {
    assert_eq!(resolve(&paths(&["a"]), &[], &[], 0, 0, false), Ok(None));
}
