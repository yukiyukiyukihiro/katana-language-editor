use std::collections::BTreeSet;

use super::super::model::{
    ActionOriginsArtifact, BranchCatalogArtifact, CANONICAL_PROFILE_IDS, InactiveProfilePredicate,
    LeafStatusRecord,
};

pub(super) fn validate_required_profiles(
    leaf: &LeafStatusRecord,
    actions: &ActionOriginsArtifact,
    branches: &BranchCatalogArtifact,
    errors: &mut Vec<String>,
) {
    if !is_nonempty_canonical_profile_subset(&leaf.required_profile_ids) {
        errors.push(format!(
            "leaf-manifest leaf {} has invalid/missing required profiles",
            leaf.leaf_id
        ));
    }
    if !matches_source_profile_partition(leaf, actions, branches) {
        errors.push(format!(
            "leaf-manifest leaf {} required profiles do not match source branch/action partitions",
            leaf.leaf_id
        ));
    }
}

pub(super) fn has_complete_profile_partition(
    active_profile_ids: &[String],
    inactive_profile_predicates: &[InactiveProfilePredicate],
) -> bool {
    profile_partition(active_profile_ids, inactive_profile_predicates, false)
}

pub(super) fn has_authenticated_profile_partition(
    active_profile_ids: &[String],
    inactive_profile_predicates: &[InactiveProfilePredicate],
) -> bool {
    profile_partition(active_profile_ids, inactive_profile_predicates, true)
}

fn profile_partition(
    active_profile_ids: &[String],
    inactive_profile_predicates: &[InactiveProfilePredicate],
    authenticated_scopes: bool,
) -> bool {
    let canonical = CANONICAL_PROFILE_IDS.into_iter().collect::<BTreeSet<_>>();
    let active = active_profile_ids
        .iter()
        .map(String::as_str)
        .collect::<BTreeSet<_>>();
    let inactive = inactive_profile_predicates
        .iter()
        .map(|predicate| predicate.profile_id.as_str())
        .collect::<BTreeSet<_>>();
    active.len() == active_profile_ids.len()
        && if authenticated_scopes {
            inactive_profile_predicates
                .iter()
                .all(|predicate| !predicate.predicate.trim().is_empty())
                && inactive_profile_predicates
                    .iter()
                    .map(|predicate| (&predicate.profile_id, &predicate.predicate))
                    .collect::<BTreeSet<_>>()
                    .len()
                    == inactive_profile_predicates.len()
        } else {
            inactive.len() == inactive_profile_predicates.len()
        }
        && active.is_subset(&canonical)
        && inactive.is_subset(&canonical)
        && active.is_disjoint(&inactive)
        && active.union(&inactive).copied().collect::<BTreeSet<_>>() == canonical
}

pub(super) fn is_nonempty_canonical_profile_subset(ids: &[String]) -> bool {
    !ids.is_empty()
        && ids
            .iter()
            .all(|id| CANONICAL_PROFILE_IDS.contains(&id.as_str()))
        && ids.iter().collect::<BTreeSet<_>>().len() == ids.len()
}

pub(super) fn matches_source_profile_partition(
    leaf: &LeafStatusRecord,
    actions: &ActionOriginsArtifact,
    branches: &BranchCatalogArtifact,
) -> bool {
    if !has_unique_source_ids(leaf) {
        return false;
    }
    let Some(mut expected) = initial_profile_intersection(leaf, actions, branches) else {
        return false;
    };
    if !intersect_branch_profiles(&mut expected, leaf, branches)
        || !intersect_action_profiles(&mut expected, leaf, actions)
    {
        return false;
    }
    !expected.is_empty() && is_exact_profile_set(&leaf.required_profile_ids, &expected)
}

fn has_unique_source_ids(leaf: &LeafStatusRecord) -> bool {
    !leaf.source_branches.is_empty()
        && !leaf.action_origin_ids.is_empty()
        && leaf.source_branches.iter().collect::<BTreeSet<_>>().len() == leaf.source_branches.len()
        && leaf.action_origin_ids.iter().collect::<BTreeSet<_>>().len()
            == leaf.action_origin_ids.len()
}

fn initial_profile_intersection(
    leaf: &LeafStatusRecord,
    actions: &ActionOriginsArtifact,
    branches: &BranchCatalogArtifact,
) -> Option<BTreeSet<String>> {
    let first_branch = branches
        .branches
        .iter()
        .find(|branch| branch.branch_id == leaf.source_branches[0])?;
    let first_action = actions
        .actions
        .iter()
        .find(|action| action.action_id == leaf.action_origin_ids[0])?;
    Some(
        first_branch
            .active_profile_ids
            .iter()
            .filter(|id| first_action.active_profile_ids.contains(id))
            .cloned()
            .collect(),
    )
}

fn intersect_branch_profiles(
    expected: &mut BTreeSet<String>,
    leaf: &LeafStatusRecord,
    branches: &BranchCatalogArtifact,
) -> bool {
    for branch_id in leaf.source_branches.iter().skip(1) {
        let Some(branch) = branches
            .branches
            .iter()
            .find(|branch| &branch.branch_id == branch_id)
        else {
            return false;
        };
        expected.retain(|id| branch.active_profile_ids.contains(id));
    }
    true
}

fn intersect_action_profiles(
    expected: &mut BTreeSet<String>,
    leaf: &LeafStatusRecord,
    actions: &ActionOriginsArtifact,
) -> bool {
    for action_id in leaf.action_origin_ids.iter().skip(1) {
        let Some(action) = actions
            .actions
            .iter()
            .find(|action| &action.action_id == action_id)
        else {
            return false;
        };
        expected.retain(|id| action.active_profile_ids.contains(id));
    }
    true
}

fn is_exact_profile_set(ids: &[String], expected: &BTreeSet<String>) -> bool {
    is_nonempty_canonical_profile_subset(ids)
        && ids.iter().cloned().collect::<BTreeSet<_>>() == *expected
        && ids.len() == expected.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_complete_cfg_profile_partition() {
        let inactive = vec![InactiveProfilePredicate {
            profile_id: "windows-latest".to_string(),
            predicate: "target_os = windows".to_string(),
        }];
        assert!(has_complete_profile_partition(
            &["macos-latest".to_string(), "ubuntu-latest".to_string()],
            &inactive,
        ));
    }

    #[test]
    fn rejects_overlapping_or_incomplete_cfg_profile_partitions() {
        let overlap = vec![InactiveProfilePredicate {
            profile_id: "windows-latest".to_string(),
            predicate: "target_os = windows".to_string(),
        }];
        assert!(!has_complete_profile_partition(
            &["macos-latest".to_string(), "windows-latest".to_string()],
            &overlap,
        ));
        assert!(!has_complete_profile_partition(
            &["macos-latest".to_string()],
            &overlap,
        ));
    }

    #[test]
    fn accepts_only_nonempty_unique_canonical_subsets() {
        assert!(is_nonempty_canonical_profile_subset(&[
            "macos-latest".into(),
            "ubuntu-latest".into(),
        ]));
        for ids in [
            vec![],
            vec!["macos-latest".into(), "macos-latest".into()],
            vec!["unknown".into()],
        ] {
            assert!(!is_nonempty_canonical_profile_subset(&ids));
        }
    }

    #[test]
    fn source_partition_allows_only_the_exact_nonempty_branch_action_intersection() {
        let branch_active = ["macos-latest", "ubuntu-latest"]
            .into_iter()
            .map(str::to_string)
            .collect::<BTreeSet<_>>();
        let action_active = ["macos-latest", "ubuntu-latest", "windows-latest"]
            .into_iter()
            .map(str::to_string)
            .collect::<BTreeSet<_>>();
        let expected = branch_active
            .intersection(&action_active)
            .cloned()
            .collect::<BTreeSet<_>>();
        assert!(is_exact_profile_set(
            &["macos-latest".into(), "ubuntu-latest".into()],
            &expected,
        ));
        for forged in [
            vec!["macos-latest".into()],
            vec![],
            vec!["macos-latest".into(), "unknown".into()],
            vec!["macos-latest".into(), "macos-latest".into()],
        ] {
            assert!(!is_exact_profile_set(&forged, &expected));
        }
        assert!(!is_exact_profile_set(
            &["macos-latest".into(), "windows-latest".into()],
            &expected,
        ));
    }

    #[test]
    fn multiple_guards_need_authenticated_scopes_and_unique_nonempty_facts() {
        let active = vec!["macos-latest".to_string()];
        let mut inactive = vec![
            InactiveProfilePredicate {
                profile_id: "windows-latest".into(),
                predicate: "unix".into(),
            },
            InactiveProfilePredicate {
                profile_id: "windows-latest".into(),
                predicate: "target_os=\"macos\"".into(),
            },
            InactiveProfilePredicate {
                profile_id: "ubuntu-latest".into(),
                predicate: "target_os=\"macos\"".into(),
            },
        ];
        assert!(!has_complete_profile_partition(&active, &inactive));
        assert!(has_authenticated_profile_partition(&active, &inactive));
        inactive.push(InactiveProfilePredicate {
            profile_id: "windows-latest".into(),
            predicate: "unix".into(),
        });
        assert!(!has_authenticated_profile_partition(&active, &inactive));
        inactive.pop();
        inactive[0].predicate.clear();
        assert!(!has_authenticated_profile_partition(&active, &inactive));
    }
}
