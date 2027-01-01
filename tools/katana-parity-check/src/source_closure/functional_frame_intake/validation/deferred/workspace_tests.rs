use super::{Group, Snapshot, Tab};

fn snapshot() -> Snapshot {
    Snapshot {
        version: 2,
        tabs: vec![
            Tab {
                path: "active.md".into(),
                pinned: false,
            },
            Tab {
                path: "second.md".into(),
                pinned: false,
            },
        ],
        active_path: Some("active.md".into()),
        expanded_directories: vec!["docs".into()],
        groups: vec![Group {
            id: "g".into(),
            name: "group".into(),
            color_hex: "#123456".into(),
            collapsed: true,
            members: vec!["second.md".into()],
        }],
    }
}

#[test]
fn expansion_accepts_external_active_tab_and_only_flag_change() {
    let before = snapshot();
    let mut after = snapshot();
    after.groups[0].collapsed = false;
    assert!(before.validate_expansion(after, "g", "active.md").is_ok());
}

#[test]
fn expansion_rejects_active_path_change() {
    let before = snapshot();
    let mut after = snapshot();
    after.active_path = Some("other.md".into());
    after.groups[0].collapsed = false;
    assert!(before.validate_expansion(after, "g", "active.md").is_err());
}

#[test]
fn expansion_rejects_group_metadata_drift() {
    let before = snapshot();
    let mut after = snapshot();
    after.groups[0].collapsed = false;
    after.groups[0].name = "different".into();
    assert_eq!(
        before.validate_expansion(after, "g", "active.md"),
        Err("deferred tab workspace does not contain the exact expansion update".into())
    );
}
