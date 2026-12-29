use super::*;

#[test]
fn accepts_a_complete_cfg_profile_partition() {
    let inactive = vec![InactiveProfilePredicate {
        profile_id: "windows-latest".into(),
        predicate: "target_os = windows".into(),
    }];
    assert!(has_complete_profile_partition(
        &["macos-latest".into(), "ubuntu-latest".into()],
        &inactive
    ));
}

#[test]
fn rejects_overlapping_or_incomplete_cfg_profile_partitions() {
    let inactive = vec![InactiveProfilePredicate {
        profile_id: "windows-latest".into(),
        predicate: "target_os = windows".into(),
    }];
    assert!(!has_complete_profile_partition(
        &["macos-latest".into(), "windows-latest".into()],
        &inactive
    ));
    assert!(!has_complete_profile_partition(
        &["macos-latest".into()],
        &inactive
    ));
}

#[test]
fn accepts_only_nonempty_unique_canonical_subsets() {
    assert!(is_nonempty_canonical_profile_subset(&[
        "macos-latest".into(),
        "ubuntu-latest".into()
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
    let branch = ["macos-latest", "ubuntu-latest"]
        .into_iter()
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    let action = ["macos-latest", "ubuntu-latest", "windows-latest"]
        .into_iter()
        .map(str::to_string)
        .collect::<BTreeSet<_>>();
    let expected = branch
        .intersection(&action)
        .cloned()
        .collect::<BTreeSet<_>>();
    assert!(is_exact_profile_set(
        &["macos-latest".into(), "ubuntu-latest".into()],
        &expected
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
        &expected
    ));
}

#[test]
fn multiple_guards_need_authenticated_scopes_and_unique_nonempty_facts() {
    let active = vec!["macos-latest".into()];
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
