use super::{
    FilenameEntry, FilenameOptions, FilenameSearchState as State, assert_paths, path, search_input,
    steady, workspace,
};
use std::path::PathBuf;

#[test]
fn query_matches_basename_or_relative_path_but_include_matches_only_relative() {
    let ws = workspace(&["dir/foo.rs", "foo.rs", "dir/bar.txt"]);
    let mut state = State::default();
    let options = FilenameOptions::new().with_regex(true);
    search_input(
        &mut state,
        Some(&ws),
        ("", ""),
        (r"^foo\.rs$", "", ""),
        options,
    );
    assert_paths(&state, &["dir/foo.rs", "foo.rs"]);
    steady(&mut state, Some(&ws), "foo", r"^foo\.rs$", "");
    assert_paths(&state, &["foo.rs"]);
    steady(&mut state, Some(&ws), "foo", "", r"^foo\.rs$");
    assert_paths(&state, &["dir/foo.rs"]);
    steady(&mut state, Some(&ws), "dir", "", "");
    assert_paths(&state, &["dir/foo.rs", "dir/bar.txt"]);
}

#[test]
fn matching_uses_native_separator_strings_without_reconstructing_paths() {
    let relative = PathBuf::from("dir").join("foo.rs");
    let ws = super::FilenameWorkspace {
        root: PathBuf::from("workspace"),
        tree: vec![
            FilenameEntry::File(PathBuf::from("workspace").join("dir").join("foo.rs")),
            FilenameEntry::File(path("foo.rs")),
        ],
    };
    let mut state = State::default();
    steady(&mut state, Some(&ws), &relative.to_string_lossy(), "", "");
    assert_eq!(state.results(), &[path("dir/foo.rs")]);
}

#[test]
fn outside_root_paths_fall_back_to_the_whole_native_path() {
    let outside = PathBuf::from("outside").join("foo.rs");
    let mut ws = workspace(&["foo.rs"]);
    ws.tree.insert(0, FilenameEntry::File(outside.clone()));
    let mut state = State::default();
    steady(&mut state, Some(&ws), &outside.to_string_lossy(), "", "");
    assert_eq!(state.results(), std::slice::from_ref(&outside));
    steady(&mut state, Some(&ws), "", "^outside", "");
    assert_eq!(state.results(), &[outside]);
}

#[test]
fn parent_components_and_raw_path_order_are_not_canonicalized() {
    let ws = workspace(&["dir/../foo.rs", "foo.rs", "dir/../foo.rs"]);
    let mut state = State::default();
    let query = PathBuf::from("dir/../foo.rs");
    steady(&mut state, Some(&ws), &query.to_string_lossy(), "", "");
    assert_paths(&state, &["dir/../foo.rs", "dir/../foo.rs"]);
}

#[test]
fn variation_selector_is_not_stripped_from_names_or_query() {
    let ws = workspace(&[
        "\u{2699}\u{fe0f}.rs",
        "\u{2699}.rs",
        "dir/\u{2699}\u{fe0f}.txt",
    ]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "\u{2699}\u{fe0f}", "", "");
    assert_paths(&state, &["\u{2699}\u{fe0f}.rs", "dir/\u{2699}\u{fe0f}.txt"]);
    steady(&mut state, Some(&ws), "\u{2699}\u{fe0f}", "rs$", "");
    assert_paths(&state, &["\u{2699}\u{fe0f}.rs"]);
}

#[test]
fn star_variation_selector_is_preserved_for_exact_filename_matching() {
    let ws = workspace(&[
        "\u{2b50}\u{fe0f}.rs",
        "\u{2b50}.rs",
        "\u{2606}.rs",
        "dir-\u{2b50}\u{fe0f}.txt",
    ]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "", "^\u{2b50}\u{fe0f}\\.rs$", "");
    assert_paths(&state, &["\u{2b50}\u{fe0f}.rs"]);
    steady(&mut state, Some(&ws), "", "^\u{2b50}\\.rs$", "");
    assert_paths(&state, &["\u{2b50}.rs"]);
    steady(&mut state, Some(&ws), "\u{2b50}\u{fe0f}", "", "");
    assert_paths(&state, &["\u{2b50}\u{fe0f}.rs", "dir-\u{2b50}\u{fe0f}.txt"]);
}

#[cfg(unix)]
#[test]
fn non_utf8_basename_and_relative_parent_are_lossy_only_for_matching() {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    let basename = path("dir").join(OsStr::from_bytes(b"bad-\xff.rs"));
    let parent = path("").join(OsStr::from_bytes(b"bad-\xfe")).join("ok.rs");
    let mut ws = workspace(&["plain.rs"]);
    ws.tree.push(FilenameEntry::File(basename.clone()));
    ws.tree.push(FilenameEntry::File(parent.clone()));
    let mut state = State::default();
    steady(&mut state, Some(&ws), "\u{fffd}", "", "");
    assert_eq!(state.results(), &[basename.clone(), parent.clone()]);
    steady(&mut state, Some(&ws), "ok", "\u{fffd}", "");
    assert_eq!(state.results(), &[parent]);
    steady(&mut state, Some(&ws), "bad-\u{fffd}.rs", "", "");
    assert_eq!(state.results(), &[basename]);
}

#[cfg(unix)]
#[test]
fn literal_backslash_in_a_unix_basename_is_not_a_separator() {
    let ws = workspace(&["dir\\foo.rs", "dir/foo.rs"]);
    let mut state = State::default();
    steady(&mut state, Some(&ws), "dir\\foo.rs", "", "");
    assert_paths(&state, &["dir\\foo.rs"]);
}
