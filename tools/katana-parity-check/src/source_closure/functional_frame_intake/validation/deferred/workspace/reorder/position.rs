use super::Snapshot;
use crate::source_closure::functional_frame_intake::validation::reorder::ReorderCase;
use std::collections::BTreeSet;

pub(super) fn matches_tab_position_change(
    before: &Snapshot,
    after: &Snapshot,
    active: &str,
    case: ReorderCase,
) -> bool {
    if !matches!(case, ReorderCase::Position) {
        return before.tabs == after.tabs;
    }
    let before_paths = before
        .tabs
        .iter()
        .map(|tab| tab.path.as_str())
        .collect::<Vec<_>>();
    let after_paths = after
        .tabs
        .iter()
        .map(|tab| tab.path.as_str())
        .collect::<Vec<_>>();
    let others_before = before_paths.iter().copied().filter(|path| *path != active);
    let others_after = after_paths.iter().copied().filter(|path| *path != active);
    before_paths != after_paths
        && before_paths.len() == after_paths.len()
        && before_paths.iter().position(|path| *path == active)
            != after_paths.iter().position(|path| *path == active)
        && others_before.eq(others_after)
        && active_stays_after_pinned(before, after, active)
        && before.tabs.iter().all(|tab| {
            after
                .tabs
                .iter()
                .any(|other| other.path == tab.path && other.pinned == tab.pinned)
        })
}

fn active_stays_after_pinned(before: &Snapshot, after: &Snapshot, active: &str) -> bool {
    let pinned = before.tabs.iter().filter(|tab| tab.pinned).count();
    let before_index = before.tabs.iter().position(|tab| tab.path == active);
    let after_index = after.tabs.iter().position(|tab| tab.path == active);
    let pinned_before = before
        .tabs
        .iter()
        .filter(|tab| tab.pinned)
        .map(|tab| tab.path.as_str());
    let pinned_after = after
        .tabs
        .iter()
        .filter(|tab| tab.pinned)
        .map(|tab| tab.path.as_str());
    before_index.is_some_and(|index| index >= pinned)
        && after_index.is_some_and(|index| index >= pinned)
        && pinned_before.eq(pinned_after)
}

pub(super) fn check_position_transition(
    before: &Snapshot,
    after: &Snapshot,
    active: &str,
) -> Result<(), String> {
    if !before
        .tabs
        .iter()
        .any(|tab| tab.path == active && !tab.pinned)
        || !valid_groups(before)
        || !valid_groups(after)
        || !removed_active_singleton(before, after, active)
        || !active_is_not_group_interior(after, active)
    {
        return Err("tab reorder position transition changed tabs or group membership".into());
    }
    Ok(())
}

fn active_is_not_group_interior(snapshot: &Snapshot, active: &str) -> bool {
    const TAB_AND_NEIGHBORS: usize = 3;
    snapshot.tabs.windows(TAB_AND_NEIGHBORS).all(|window| {
        window[1].path != active
            || !snapshot.groups.iter().any(|group| {
                group.members.contains(&window[0].path) && group.members.contains(&window[2].path)
            })
    })
}

fn valid_groups(snapshot: &Snapshot) -> bool {
    let mut ids = BTreeSet::new();
    let mut members = BTreeSet::new();
    snapshot.groups.iter().all(|group| {
        !group.id.is_empty()
            && ids.insert(&group.id)
            && !group.members.is_empty()
            && super::valid_members(snapshot, group)
            && group
                .members
                .iter()
                .all(|member| members.insert(member.as_str()))
    })
}

fn removed_active_singleton(before: &Snapshot, after: &Snapshot, active: &str) -> bool {
    let sources = before
        .groups
        .iter()
        .filter(|group| group.members == [active])
        .count();
    sources == 1
        && before
            .groups
            .iter()
            .filter(|group| group.members != [active])
            .eq(after.groups.iter())
}
