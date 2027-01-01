use super::{WorkspaceSearchEntry as Entry, WorkspaceSearchSnapshot as Snapshot};
use crate::{FilenameEntry, FilenameWorkspace};
use std::path::PathBuf;

fn directory(children: Vec<Entry>) -> Entry {
    Entry::Directory {
        path: PathBuf::new(),
        children,
    }
}

#[test]
fn collects_only_snapshot_files_in_depth_first_order_without_deduplication() {
    let a = PathBuf::from("a.md");
    let b = PathBuf::from("nested/b.txt");
    let workspace = Snapshot {
        root: PathBuf::from("root"),
        tree: vec![
            Entry::File(a.clone()),
            directory(vec![directory(vec![]), Entry::File(b.clone())]),
            Entry::File(a.clone()),
        ],
    };
    assert_eq!(workspace.candidate_files(), vec![a.clone(), b, a]);
}

#[test]
fn markdown_descendants_preserve_nested_order_and_filter_extensions_case_insensitively() {
    let entry = directory(vec![
        Entry::File(PathBuf::from("first.MD")),
        directory(vec![
            Entry::File(PathBuf::from("nested/second.markdown")),
            Entry::File(PathBuf::from("nested/ignored.txt")),
            directory(vec![Entry::File(PathBuf::from("deep/third.Md"))]),
        ]),
        Entry::File(PathBuf::from("last.MarkDown")),
    ]);

    assert_eq!(
        entry.markdown_descendants(),
        Some(vec![
            PathBuf::from("first.MD"),
            PathBuf::from("nested/second.markdown"),
            PathBuf::from("deep/third.Md"),
            PathBuf::from("last.MarkDown"),
        ])
    );
}

#[test]
fn markdown_descendants_distinguish_files_from_empty_directories() {
    assert_eq!(
        Entry::File(PathBuf::from("doc.md")).markdown_descendants(),
        None
    );
    assert_eq!(directory(vec![]).markdown_descendants(), Some(vec![]));
}

#[test]
fn filename_names_are_the_same_types_with_unchanged_constructors_and_fields() {
    let entry: Entry = FilenameEntry::File(PathBuf::from("doc.md"));
    let workspace: Snapshot = FilenameWorkspace {
        root: PathBuf::from("root"),
        tree: vec![directory(vec![entry.clone()])],
    };
    let alias: FilenameWorkspace = workspace.clone();
    let alias_entry: FilenameEntry = entry;
    assert_eq!(alias.root, workspace.root);
    assert_eq!(alias.tree, vec![directory(vec![alias_entry])]);
    assert_eq!(alias, workspace);
}
