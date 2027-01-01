use serde::Deserialize;
use std::collections::BTreeSet;

mod reorder;
mod validation;
pub(in crate::source_closure::functional_frame_intake::validation) use reorder::validate_reorder;

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub(super) struct Snapshot {
    version: u32,
    tabs: Vec<Tab>,
    #[serde(deserialize_with = "required_option")]
    active_path: Option<String>,
    expanded_directories: Vec<String>,
    groups: Vec<Group>,
}

fn required_option<'de, D, T>(deserializer: D) -> Result<Option<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Option::<T>::deserialize(deserializer)
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Tab {
    path: String,
    pinned: bool,
}

#[derive(Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Group {
    id: String,
    name: String,
    color_hex: String,
    collapsed: bool,
    members: Vec<String>,
}

fn same_expanded(before: &[String], after: &[String]) -> bool {
    let before_set: BTreeSet<_> = before.iter().collect();
    let after_set: BTreeSet<_> = after.iter().collect();
    before_set.len() == before.len() && after_set.len() == after.len() && before_set == after_set
}

#[test]
fn expanded_directory_order_is_not_persistent_but_membership_is() {
    let before = ["a".into(), "b".into()];
    assert!(same_expanded(&before, &["b".into(), "a".into()]));
    assert!(!same_expanded(&before, &["b".into(), "c".into()]));
    assert!(!same_expanded(
        &before,
        &["a".into(), "b".into(), "b".into()]
    ));
}

#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;
