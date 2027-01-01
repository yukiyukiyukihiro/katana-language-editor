use super::support::{TestResult, hit, reversed, with_fs, write};
use crate::{Activation, WorkspaceNavigationCoordinator as Coordinator};
use std::{fs, rc::Rc};

#[test]
fn raw_path_alias_is_a_distinct_registry_identity() -> TestResult {
    with_fs(|root| {
        let path = write(root, "file.md", b"disk")?;
        fs::create_dir(root.join("child"))?;
        let alias = root.join("child").join("..").join("file.md");
        let mut coordinator = Coordinator::new();
        coordinator.select_filename(&path, false)?;
        let first = coordinator.active_host().ok_or("first")?.clone();
        let before = first.state();
        assert_eq!(
            coordinator.select_filename(&alias, false)?,
            Activation::Opened
        );
        assert_eq!(coordinator.paths().count(), 2);
        assert_eq!(coordinator.active_path(), Some(alias.as_path()));
        assert_raw_alias(&coordinator, &first, &path, &alias)?;
        assert_eq!(first.state(), before);
        assert_eq!(fs::read(&path)?, b"disk");
        Ok(())
    })
}

fn assert_raw_alias(
    coordinator: &Coordinator,
    first: &crate::FunctionalEditorHost,
    path: &std::path::Path,
    alias: &std::path::Path,
) -> TestResult {
    assert_eq!(fs::canonicalize(path)?, fs::canonicalize(alias)?);
    assert_eq!(coordinator.paths().collect::<Vec<_>>(), vec![path, alias]);
    let second = coordinator.active_host().ok_or("alias host")?;
    assert!(!Rc::ptr_eq(&first.shared(), &second.shared()));
    assert_eq!(first.state(), second.state());
    Ok(())
}

#[test]
fn snippet_byte_ranges_never_change_host_selection_or_line_value() -> TestResult {
    with_fs(|root| {
        let path = write(root, "unicode.md", "日🙂\n本文".as_bytes())?;
        let mut coordinator = Coordinator::new();
        coordinator.select_filename(&path, false)?;
        assert_range_ignored(&mut coordinator, &path)?;
        Ok(())
    })
}

fn assert_range_ignored(coordinator: &mut Coordinator, path: &std::path::Path) -> TestResult {
    let host = coordinator.active_host().ok_or("active")?.clone();
    let before = host.state();
    coordinator.select_markdown_hit(&hit(path, 1, reversed(usize::MAX, 0)), false)?;
    assert_eq!(host.state(), before);
    assert_eq!(coordinator.scroll_to_line(), Some(1));
    coordinator.select_markdown_hit(&hit(path, usize::MAX, reversed(4, 1)), false)?;
    assert_eq!(host.state(), before);
    assert_eq!(coordinator.scroll_to_line(), Some(usize::MAX));
    assert!(Rc::ptr_eq(
        &host.shared(),
        &coordinator.active_host().ok_or("active")?.shared()
    ));
    Ok(())
}
