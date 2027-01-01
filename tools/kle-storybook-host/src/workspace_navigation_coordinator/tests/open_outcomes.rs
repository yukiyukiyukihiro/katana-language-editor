use super::support::{TestResult, hit, reversed, with_fs, write};
use crate::{WorkspaceOpenError, WorkspaceUnsupportedKind as Kind};
use std::path::Path;

#[test]
fn virtual_path_missing_gate_and_emitted_markdown_have_distinct_outer_effects() -> TestResult {
    with_fs(|root| {
        for mode in [
            crate::WorkspaceViewMode::PreviewOnly,
            crate::WorkspaceViewMode::CodeOnly,
            crate::WorkspaceViewMode::Split,
        ] {
            let mut loaded = super::support::existing_documents(root)?;
            loaded.coordinator.set_active_view_mode(mode);
            let hosts = [loaded.first_host.clone(), loaded.second_host.clone()];
            let before = super::support::RegistrySnapshot::capture(&loaded.coordinator, &hosts);
            assert_virtual_routes(&mut loaded.coordinator)?;
            before.assert_unchanged(&mut loaded.coordinator)?;
            loaded.assert_disk_unchanged()?;
        }
        let mut empty = crate::WorkspaceNavigationCoordinator::new();
        let before = super::support::RegistrySnapshot::capture(&empty, &[]);
        assert_virtual_routes(&mut empty)?;
        before.assert_unchanged(&mut empty)?;
        Ok(())
    })
}

fn assert_virtual_routes(coordinator: &mut crate::WorkspaceNavigationCoordinator) -> TestResult {
    let path = Path::new("Katana://linter/guide");
    coordinator.set_search_modal_open(true);
    let before = super::outer_state::OuterState::capture(coordinator);
    assert_eq!(
        coordinator.select_filename(path, false)?,
        crate::Activation::Missing
    );
    before.assert_unchanged(coordinator);
    let result = coordinator.select_markdown_hit(&hit(path, 7, reversed(2, 1)), false);
    assert!(matches!(result,
        Err(WorkspaceOpenError::UnsupportedDocumentKind { path: raw, kind: Kind::VirtualPath })
            if raw == path
    ));
    before.assert_action(coordinator, Some(7));
    Ok(())
}

#[test]
fn unsupported_kinds_are_typed_and_keep_the_raw_path() -> TestResult {
    with_fs(|root| {
        let mut coordinator = crate::WorkspaceNavigationCoordinator::new();
        for name in ["a.PDF", "b.SvG", "c.JPG", "d.XLSX", "e.PPTX"] {
            assert_unsupported_file(&mut coordinator, root, name)?;
        }
        let virtual_path = Path::new("Katana://linter/guide");
        let result = coordinator.select_markdown_hit(&hit(virtual_path, 7, reversed(2, 1)), true);
        assert!(
            matches!(result, Err(WorkspaceOpenError::UnsupportedDocumentKind { path, kind: Kind::VirtualPath }) if path.as_path() == virtual_path)
        );
        assert_eq!(coordinator.scroll_to_line(), Some(7));
        Ok(())
    })
}

fn assert_unsupported_file(
    coordinator: &mut crate::WorkspaceNavigationCoordinator,
    root: &Path,
    name: &str,
) -> TestResult {
    let path = write(root, name, b"ascii")?;
    let expected = if ["PDF", "XLSX", "PPTX"]
        .iter()
        .any(|ext| name.ends_with(ext))
    {
        Kind::BinaryDocument
    } else {
        Kind::Image
    };
    let result = coordinator.select_filename(&path, false);
    assert!(
        matches!(result, Err(WorkspaceOpenError::UnsupportedDocumentKind { path: rejected, kind }) if rejected == path && kind == expected)
    );
    assert_eq!(coordinator.open_count(), 0);
    Ok(())
}

#[test]
fn filename_error_keeps_old_line_and_successful_switch_clears_it() -> TestResult {
    with_fs(|root| {
        let first = write(root, "line-first.md", b"first")?;
        let second = write(root, "line-second.md", b"second")?;
        let invalid = write(root, "bad.md", &[0xff])?;
        let mut coordinator = crate::WorkspaceNavigationCoordinator::new();
        coordinator.select_markdown_hit(&hit(&first, 12, 0..0), false)?;
        assert_filename_error_preserves_line(&mut coordinator, &invalid)?;
        assert_eq!(coordinator.scroll_to_line(), Some(12));
        coordinator.select_filename(&second, false)?;
        assert_eq!(coordinator.scroll_to_line(), None);
        Ok(())
    })
}

fn assert_filename_error_preserves_line(
    coordinator: &mut crate::WorkspaceNavigationCoordinator,
    path: &Path,
) -> TestResult {
    let canonical = std::fs::canonicalize(path)?;
    let expected = std::fs::read_to_string(&canonical)
        .err()
        .ok_or("expected read error")?;
    let result = coordinator.select_filename(path, false);
    super::support::assert_io_error(result, path, &canonical, &expected)
}
