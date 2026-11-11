use std::path::PathBuf;

use super::TestResult;
use super::adapter::{Case, raw_paths};
use super::fixture::{directory, file, root, tree};

#[test]
fn filename_and_relative_path_are_alternative_query_targets() -> TestResult<()> {
    let root = root();
    let paths = vec![root.join("other/needle.md"), root.join("needle/plain.bin")];
    let tree: Vec<_> = paths.iter().cloned().map(file).collect();
    let case = Case::new("needle", &[], &[])?;
    assert_eq!(case.compare(&tree, &root, 0), paths);
    assert_eq!(
        Case::new(r"^needle\.md$", &[], &[])?.compare(&tree, &root, 5),
        vec![paths[0].clone()]
    );
    assert_eq!(
        Case::new("^needle/", &[], &[])?.compare(&tree, &root, 5),
        vec![paths[1].clone()]
    );
    Ok(())
}

#[test]
fn valid_filters_are_case_sensitive_or_lists_with_exclude_priority() -> TestResult<()> {
    let root = root();
    let paths = [
        "UPPER/keep.md",
        "upper/keep.md",
        "notes/keep.rs",
        "UPPER/deny.md",
    ];
    let tree: Vec<_> = paths.iter().map(|path| file(root.join(path))).collect();
    let case = Case::new("KEEP|DENY", &["UPPER", r"\.rs$"], &["deny"])?;
    let expected = vec![root.join(paths[0]), root.join(paths[2])];
    assert_eq!(case.compare(&tree, &root, 4), expected);
    Ok(())
}

#[test]
fn invalid_regex_query_disables_only_query_predicate() -> TestResult<()> {
    let root = root();
    let tree = tree(&root);
    let invalid = Case::new("[", &[r"\.md$"], &["raw", "outside"])?;
    let unfiltered = Case::new("", &[r"\.md$"], &["raw", "outside"])?;
    for bits in 4..8 {
        let hits = invalid.compare(&tree, &root, bits);
        assert!(!hits.is_empty());
        assert_eq!(hits, unfiltered.compare(&tree, &root, bits));
    }
    Ok(())
}

#[test]
fn whole_word_regex_preserves_fixed_non_grouped_alternation() -> TestResult<()> {
    let root = root();
    let paths = ["catapult", "bobdog", "scat", "dogma", "cat", "dog"];
    let tree: Vec<_> = paths.iter().map(|path| file(root.join(path))).collect();
    let case = Case::new("cat|dog", &[], &[])?;
    let expected: Vec<_> = [0, 1, 4, 5].map(|index| root.join(paths[index])).into();
    assert_eq!(case.compare(&tree, &root, 7), expected);
    Ok(())
}

#[test]
fn nested_directories_are_not_candidates_but_children_are_visited() -> TestResult<()> {
    let root = root();
    let child = root.join("plain/child.bin");
    let tree = vec![directory(
        root.join("needle"),
        vec![directory(
            root.join("needle/deep"),
            vec![file(child.clone())],
        )],
    )];
    assert!(
        Case::new("needle", &[], &[])?
            .compare(&tree, &root, 0)
            .is_empty()
    );
    assert_eq!(
        Case::new("child", &[], &[])?.compare(&tree, &root, 0),
        vec![child]
    );
    Ok(())
}

#[test]
fn reverse_tree_order_duplicates_and_more_than_fifty_hits_are_preserved() -> TestResult<()> {
    let root = root();
    let mut paths: Vec<_> = (0..64)
        .rev()
        .map(|index| root.join(format!("hit-{index:02}.bin")))
        .collect();
    paths.push(root.join("hit-63.bin"));
    let tree: Vec<_> = paths.iter().cloned().map(file).collect();
    let hits = Case::new("hit", &[], &[])?.compare(&tree, &root, 0);
    assert_eq!(hits.len(), 65);
    assert_eq!(hits, paths);
    Ok(())
}

#[test]
fn raw_tree_paths_and_outside_root_fallback_are_not_rebuilt() -> TestResult<()> {
    let root = root();
    let paths = [
        root.join("raw//./needle.md"),
        root.join("raw/../needle.md"),
        PathBuf::from("/kle-filename-oracle-outside/needle.md"),
        PathBuf::from("relative/needle.md"),
    ];
    let tree: Vec<_> = paths.iter().cloned().map(file).collect();
    let hits = Case::new("needle", &[], &[])?.compare(&tree, &root, 0);
    assert_eq!(raw_paths(&hits), raw_paths(&paths));
    let outside = Case::new("^/kle-filename-oracle-outside/", &[], &[])?;
    assert_eq!(outside.compare(&tree, &root, 5), vec![paths[2].clone()]);
    let outside_filter = Case::new("", &["^/kle-filename-oracle-outside/"], &[])?;
    assert_eq!(
        outside_filter.compare(&tree, &root, 0),
        vec![paths[2].clone()]
    );
    Ok(())
}

#[test]
fn unicode_vs16_is_preserved_in_native_name_and_relative_strings() -> TestResult<()> {
    let root = root();
    let paths = [
        root.join("日本語/\u{2b50}\u{fe0f}.md"),
        root.join("日本語/\u{2b50}.md"),
    ];
    let tree: Vec<_> = paths.iter().cloned().map(file).collect();
    let with_vs16 = Case::new("^\u{2b50}\u{fe0f}\\.md$", &["^日本語/"], &[])?;
    let without_vs16 = Case::new("^\u{2b50}\\.md$", &["^日本語/"], &[])?;
    assert_eq!(with_vs16.compare(&tree, &root, 5), vec![paths[0].clone()]);
    assert_eq!(
        without_vs16.compare(&tree, &root, 5),
        vec![paths[1].clone()]
    );
    Ok(())
}

#[cfg(unix)]
#[test]
fn non_utf8_tree_paths_use_fixed_native_lossy_strings_without_fs() -> TestResult<()> {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let root = root();
    let path = root.join(OsString::from_vec(b"raw\xff/needle\xfe.md".to_vec()));
    let tree = vec![file(path.clone())];
    let case = Case::new("\u{fffd}", &["raw\u{fffd}"], &[])?;
    assert_eq!(case.compare(&tree, &root, 0), vec![path]);
    Ok(())
}
