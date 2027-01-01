use super::{Activation, TestResult, TextDocumentRegistry, write};
use std::path::{Path, PathBuf};

pub(super) fn four_documents(root: &Path) -> TestResult<(TextDocumentRegistry, Vec<PathBuf>)> {
    let mut registry = TextDocumentRegistry::new();
    let mut paths = Vec::new();
    for name in ["A.md", "B.md", "C.md", "D.md"] {
        let path = write(root, name, name.as_bytes())?;
        assert_eq!(
            registry.activate_text(&path, name == "D.md")?,
            Activation::Opened
        );
        paths.push(path);
    }
    Ok((registry, paths))
}

pub(super) fn assert_layout(
    registry: &TextDocumentRegistry,
    paths: &[PathBuf],
    expected: &[(usize, bool)],
    active_index: usize,
) {
    assert_eq!(registry.open_count(), expected.len());
    for ((path, (index, pinned)), position) in registry.paths().zip(expected).zip(0..) {
        assert_eq!(path.as_os_str(), paths[*index].as_os_str());
        assert_eq!(registry.is_pinned(position), Some(*pinned));
    }
    assert_eq!(
        registry.active_path().map(Path::as_os_str),
        Some(paths[active_index].as_os_str())
    );
}

pub(super) fn close_file(
    registry: &mut TextDocumentRegistry,
    root: &Path,
    name: &str,
    pinned: bool,
) -> TestResult<PathBuf> {
    let path = write(root, name, b"disk")?;
    assert_eq!(registry.activate_text(&path, false)?, Activation::Opened);
    let index = registry.open_count() - 1;
    assert_eq!(registry.is_pinned(index), Some(false));
    if pinned {
        assert_eq!(registry.toggle_pin(index), Some(true));
    }
    let index = registry
        .paths()
        .position(|item| item == path)
        .ok_or("loaded path")?;
    assert_eq!(registry.force_close(index), Some(path.clone()));
    assert_eq!(std::fs::read(&path)?, b"disk");
    Ok(path)
}

pub(super) fn assert_queue(
    registry: &TextDocumentRegistry,
    root: &Path,
    expected: &[(&str, bool)],
) {
    let actual = registry
        .recently_closed()
        .map(|(path, pin)| (path.as_os_str().to_owned(), pin))
        .collect::<Vec<_>>();
    let expected = expected
        .iter()
        .map(|(name, pin)| (root.join(name).into_os_string(), *pin))
        .collect::<Vec<_>>();
    assert_eq!(actual, expected);
}
