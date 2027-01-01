use super::{WorkspaceTabEntry as Entry, derive_tab_order};
use crate::{TextTabGroup, WorkspaceDocumentView};
use std::path::PathBuf;

const ORDERED_EXAMPLE_DOCUMENT_COUNT: usize = 4;
const EXPECTED_ORDER_ENTRY_COUNT: usize = 5;
const GROUP_ORDER_ENTRY_COUNT: usize = 6;
const EXACT_PATH_ORDER_ENTRY_COUNT: usize = 4;
const LAST_GROUP_DOCUMENT_INDEX: usize = 3;

fn document(path: &str, pinned: bool, loaded: bool) -> WorkspaceDocumentView {
    WorkspaceDocumentView {
        path: PathBuf::from(path),
        pinned,
        loaded,
    }
}

fn group(id: &str, collapsed: bool, members: &[&str]) -> TextTabGroup {
    TextTabGroup {
        id: id.into(),
        name: id.into(),
        color_hex: "#112233".into(),
        collapsed,
        members: members.iter().map(|member| (*member).into()).collect(),
    }
}

fn ordered_example() -> (
    [WorkspaceDocumentView; ORDERED_EXAMPLE_DOCUMENT_COUNT],
    [TextTabGroup; 1],
) {
    (
        [
            document("tail", false, true),
            document("pin", true, true),
            document("member-b", false, true),
            document("member-a", false, true),
        ],
        [group("g", false, &["member-a", "pin", "member-b"])],
    )
}

fn expected_order() -> [Entry; EXPECTED_ORDER_ENTRY_COUNT] {
    [
        Entry::Document {
            document_index: 1,
            group_index: None,
        },
        Entry::GroupHeader { group_index: 0 },
        Entry::Document {
            document_index: 2,
            group_index: Some(0),
        },
        Entry::Document {
            document_index: LAST_GROUP_DOCUMENT_INDEX,
            group_index: Some(0),
        },
        Entry::Document {
            document_index: 0,
            group_index: None,
        },
    ]
}

fn group_order_expectation() -> [Entry; GROUP_ORDER_ENTRY_COUNT] {
    [
        header(0),
        header(1),
        document_entry(0, Some(1)),
        header(2),
        document_entry(0, Some(2)),
        document_entry(1, None),
    ]
}

fn exact_path_order() -> [Entry; EXACT_PATH_ORDER_ENTRY_COUNT] {
    [
        header(0),
        document_entry(0, Some(0)),
        document_entry(1, None),
        document_entry(2, None),
    ]
}

fn header(group_index: usize) -> Entry {
    Entry::GroupHeader { group_index }
}

fn document_entry(document_index: usize, group_index: Option<usize>) -> Entry {
    Entry::Document {
        document_index,
        group_index,
    }
}

#[test]
fn pinned_groups_members_and_ungrouped_follow_source_order() {
    let (documents, groups) = ordered_example();
    assert_eq!(derive_tab_order(&documents, &groups), expected_order());
}

#[test]
fn empty_collapsed_and_duplicate_memberships_are_retained() {
    let documents = [
        document("shared", false, false),
        document("free", false, true),
    ];
    let groups = [
        group("empty", true, &[]),
        group("first", true, &["shared"]),
        group("second", false, &["shared"]),
    ];
    let documents_before = documents.clone();
    let groups_before = groups.clone();
    let actual = derive_tab_order(&documents, &groups);

    assert_eq!(documents, documents_before);
    assert_eq!(groups, groups_before);
    assert_eq!(actual, group_order_expectation());
}

#[test]
fn empty_documents_and_groups_produce_empty_order() {
    assert!(derive_tab_order(&[], &[]).is_empty());
}

#[test]
fn membership_uses_exact_display_path_not_prefix_or_neighbor() {
    let documents = [
        document("/workspace/a.md", false, true),
        document("/workspace/a.md.b", false, true),
        document("/workspace/other.md", false, true),
    ];
    let groups = [group("g", false, &["/workspace/a.md"])];

    assert_eq!(derive_tab_order(&documents, &groups), exact_path_order());
}

#[cfg(unix)]
fn loaded_document(path: PathBuf) -> WorkspaceDocumentView {
    WorkspaceDocumentView {
        path,
        pinned: false,
        loaded: true,
    }
}

#[cfg(unix)]
#[test]
fn distinct_non_utf8_paths_with_same_display_are_not_deduplicated() {
    use std::os::unix::ffi::OsStringExt;

    let first = PathBuf::from(std::ffi::OsString::from_vec(b"/workspace/\xff.md".to_vec()));
    let second = PathBuf::from(std::ffi::OsString::from_vec(b"/workspace/\xfe.md".to_vec()));
    assert_ne!(first, second);
    assert_eq!(first.display().to_string(), second.display().to_string());
    let documents = [
        loaded_document(first.clone()),
        loaded_document(second.clone()),
    ];
    let member = first.display().to_string();
    let groups = [group("g", false, &[member.as_str()])];
    let documents_before = documents.clone();

    assert_eq!(
        derive_tab_order(&documents, &groups),
        [
            header(0),
            document_entry(0, Some(0)),
            document_entry(1, Some(0)),
        ]
    );
    assert_eq!(documents, documents_before);
    assert_eq!(documents[0].path, first);
    assert_eq!(documents[1].path, second);
}
