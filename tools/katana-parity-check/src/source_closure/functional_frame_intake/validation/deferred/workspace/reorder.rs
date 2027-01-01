use super::{Group, Snapshot, same_expanded};
use crate::source_closure::functional_frame_intake::validation::reorder::ReorderCase;
use crate::source_closure::{consumer_artifact_intake::files::safe_file, fingerprint::sha256_hex};
use std::{collections::BTreeSet, fs, path::Path};

mod position;

pub(in crate::source_closure::functional_frame_intake::validation) fn validate_reorder(
    root: &Path,
    active: &str,
    case: ReorderCase,
) -> Result<(String, String, usize, usize), String> {
    let (before, before_hash) = read(root, "workspace-before.json")?;
    let (after, after_hash) = read(root, "workspace-after.json")?;
    if before.version != after.version
        || !has_distinct_tabs(&before)
        || !has_distinct_tabs(&after)
        || !position::matches_tab_position_change(&before, &after, active, case)
        || before.active_path.as_deref() != Some(active)
        || before.active_path != after.active_path
        || !same_expanded(&before.expanded_directories, &after.expanded_directories)
    {
        return Err("tab reorder altered document order, active path or workspace context".into());
    }
    match case {
        ReorderCase::Transfer => check_group_transition(&before, &after)?,
        ReorderCase::Ungroup => check_ungroup_transition(&before, &after, active)?,
        ReorderCase::Position => position::check_position_transition(&before, &after, active)?,
    }
    let before_index = before
        .tabs
        .iter()
        .position(|tab| tab.path == active)
        .unwrap_or(usize::MAX);
    let after_index = after
        .tabs
        .iter()
        .position(|tab| tab.path == active)
        .unwrap_or(usize::MAX);
    Ok((before_hash, after_hash, before_index, after_index))
}

fn check_ungroup_transition(
    before: &Snapshot,
    after: &Snapshot,
    active: &str,
) -> Result<(), String> {
    if before.tabs.first().is_none_or(|tab| tab.path != active)
        || !valid_ungroup_source(before, active)
        || !matches_ungrouped_groups(before, after, active)
    {
        return Err("tab reorder membership does not match a single same-position ungroup".into());
    }
    Ok(())
}

fn valid_ungroup_source(before: &Snapshot, active: &str) -> bool {
    let mut group_ids = BTreeSet::new();
    let mut member_paths = BTreeSet::new();
    before.groups.iter().all(|group| {
        !group.id.is_empty()
            && group_ids.insert(&group.id)
            && !group.members.is_empty()
            && valid_members(before, group)
            && group
                .members
                .iter()
                .all(|member| member_paths.insert(member.as_str()))
    }) && member_paths.contains(active)
}

fn matches_ungrouped_groups(before: &Snapshot, after: &Snapshot, active: &str) -> bool {
    let mut remaining = after.groups.iter();
    for group in &before.groups {
        if group.members.len() == 1 && group.members[0] == active {
            continue;
        }
        let Some(next) = remaining.next() else {
            return false;
        };
        if !same_group_presentation(group, next)
            || !group
                .members
                .iter()
                .filter(|member| *member != active)
                .eq(&next.members)
        {
            return false;
        }
    }
    remaining.next().is_none()
}

fn read(root: &Path, name: &str) -> Result<(Snapshot, String), String> {
    let path = safe_file(root, name, "tab reorder workspace snapshot")?;
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let snapshot = serde_json::from_slice(&bytes)
        .map_err(|error| format!("invalid tab reorder workspace snapshot: {error}"))?;
    Ok((snapshot, sha256_hex(&bytes)))
}

fn check_group_transition(before: &Snapshot, after: &Snapshot) -> Result<(), String> {
    let ([source, destination], [applied]) = (before.groups.as_slice(), after.groups.as_slice())
    else {
        return Err("tab reorder group population differs from singleton transfer".into());
    };
    let [moved] = source.members.as_slice() else {
        return Err("tab reorder source group must contain exactly one tab".into());
    };
    if source.id.is_empty()
        || destination.id.is_empty()
        || source.id == destination.id
        || !same_group_presentation(destination, applied)
        || destination.members.is_empty()
        || destination.members.contains(moved)
        || !valid_members(before, source)
        || !valid_members(before, destination)
        || !applied
            .members
            .iter()
            .eq(destination.members.iter().chain([moved]))
    {
        return Err(
            "tab reorder membership does not match the same-position group transfer".into(),
        );
    }
    Ok(())
}

fn same_group_presentation(before: &Group, after: &Group) -> bool {
    before.id == after.id
        && before.name == after.name
        && before.color_hex == after.color_hex
        && before.collapsed == after.collapsed
}

fn has_distinct_tabs(snapshot: &Snapshot) -> bool {
    let paths = snapshot
        .tabs
        .iter()
        .map(|tab| tab.path.as_str())
        .collect::<BTreeSet<_>>();
    !paths.contains("") && paths.len() == snapshot.tabs.len()
}

fn valid_members(snapshot: &Snapshot, group: &Group) -> bool {
    let members = group.members.iter().collect::<BTreeSet<_>>();
    members.len() == group.members.len()
        && members.into_iter().all(|member| {
            snapshot
                .tabs
                .iter()
                .any(|tab| &tab.path == member && !tab.pinned)
        })
}
