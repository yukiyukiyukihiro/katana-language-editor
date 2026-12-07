use super::{
    FilenameEntry, FilenameOptions, FilenameSearchOutcome as Outcome, FilenameSearchState as State,
    assert_paths, file, search_input, steady, workspace,
};
use std::path::PathBuf;

const SIXTY_FIVE_HITS: &[&str] = &[
    "hit-64.bin",
    "hit-63.bin",
    "hit-62.bin",
    "hit-61.bin",
    "hit-60.bin",
    "hit-59.bin",
    "hit-58.bin",
    "hit-57.bin",
    "hit-56.bin",
    "hit-55.bin",
    "hit-54.bin",
    "hit-53.bin",
    "hit-52.bin",
    "hit-51.bin",
    "hit-50.bin",
    "hit-49.bin",
    "hit-48.bin",
    "hit-47.bin",
    "hit-46.bin",
    "hit-45.bin",
    "hit-44.bin",
    "hit-43.bin",
    "hit-42.bin",
    "hit-41.bin",
    "hit-40.bin",
    "hit-39.bin",
    "hit-38.bin",
    "hit-37.bin",
    "hit-36.bin",
    "hit-35.bin",
    "hit-34.bin",
    "hit-33.bin",
    "hit-32.bin",
    "hit-31.bin",
    "hit-30.bin",
    "hit-29.bin",
    "hit-28.bin",
    "hit-27.bin",
    "hit-26.bin",
    "hit-25.bin",
    "hit-24.bin",
    "hit-23.bin",
    "hit-22.bin",
    "hit-21.bin",
    "hit-20.bin",
    "hit-19.bin",
    "hit-18.bin",
    "hit-17.bin",
    "hit-16.bin",
    "hit-15.bin",
    "hit-14.bin",
    "hit-13.bin",
    "hit-12.bin",
    "hit-11.bin",
    "hit-10.bin",
    "hit-9.bin",
    "hit-8.bin",
    "hit-7.bin",
    "hit-6.bin",
    "hit-5.bin",
    "hit-4.bin",
    "hit-3.bin",
    "hit-2.bin",
    "hit-1.bin",
    "hit-0.bin",
];

#[test]
fn visits_all_files_depth_first_without_sorting_dedup_or_extension_restrictions() {
    let mut ws = workspace(&[]);
    ws.tree = mixed_tree();
    let mut state = State::default();
    assert_eq!(
        steady(&mut state, Some(&ws), "", ".", ""),
        Outcome::Recomputed
    );
    assert_paths(
        &state,
        &[
            "z.bin",
            "dir/no_extension",
            "a.txt",
            "z.bin",
            "dir/last.RS",
            "tail.md",
        ],
    );
}

fn mixed_tree() -> Vec<FilenameEntry> {
    vec![
        file("z.bin"),
        FilenameEntry::Directory {
            path: PathBuf::new(),
            children: vec![
                file("dir/no_extension"),
                FilenameEntry::Directory {
                    path: PathBuf::new(),
                    children: vec![file("a.txt"), file("z.bin")],
                },
                FilenameEntry::Directory {
                    path: PathBuf::new(),
                    children: vec![],
                },
                file("dir/last.RS"),
            ],
        },
        file("tail.md"),
    ]
}

#[test]
fn sixty_five_hits_are_not_capped_at_fifty() {
    let mut ws = workspace(&[]);
    ws.tree = (0..65)
        .rev()
        .map(|index| file(&format!("hit-{index}.bin")))
        .collect();
    let mut state = State::default();
    steady(&mut state, Some(&ws), "hit-", "", "");
    assert_eq!(state.results().len(), 65);
    assert_paths(&state, SIXTY_FIVE_HITS);
}

#[test]
fn directories_never_become_candidates() {
    let mut ws = workspace(&[]);
    ws.tree = vec![FilenameEntry::Directory {
        path: PathBuf::new(),
        children: vec![FilenameEntry::Directory {
            path: PathBuf::new(),
            children: vec![],
        }],
    }];
    let mut state = State::default();
    assert_eq!(
        steady(&mut state, Some(&ws), "workspace", "", ""),
        Outcome::Recomputed
    );
    assert_paths(&state, &[]);
}

#[test]
fn missing_basename_is_empty_and_raw_empty_path_is_preserved() {
    let mut ws = workspace(&[]);
    ws.tree = vec![FilenameEntry::File(PathBuf::new()), file("foo.rs")];
    let mut state = State::default();
    let options = FilenameOptions::new().with_regex(true);
    let outcome = search_input(&mut state, Some(&ws), ("", ""), ("[", "", ""), options);
    assert_eq!(outcome, Outcome::Recomputed);
    assert!(state.plan().query_error().is_some());
    assert_eq!(state.results(), &[PathBuf::new(), super::path("foo.rs")]);
}
