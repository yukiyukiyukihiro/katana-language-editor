use super::support::{TestResult, with_fs, write};
use crate::{
    Activation, WorkspaceNavigationCoordinator as Coordinator, WorkspaceUnsupportedKind as Kind,
};
use std::path::Path;

#[cfg(unix)]
#[path = "admission_nonutf8.rs"]
mod admission_nonutf8;

#[test]
fn default_and_new_both_start_empty() {
    for mut coordinator in [Coordinator::default(), Coordinator::new()] {
        assert_eq!(coordinator.open_count(), 0);
        assert_eq!(coordinator.active_path(), None);
        assert_eq!(
            coordinator.active_view_mode(),
            crate::WorkspaceViewMode::PreviewOnly
        );
        assert_eq!(coordinator.scroll_to_line(), None);
        assert!(!coordinator.search_modal_open());
        coordinator.set_active_view_mode(crate::WorkspaceViewMode::Split);
        assert_eq!(coordinator.active_path(), None);
        assert!(coordinator.view_modes.is_empty());
    }
}

#[test]
fn every_known_image_and_binary_extension_is_rejected_case_insensitively() -> TestResult {
    with_fs(|root| {
        for (lower, upper, kind) in [
            ("png", "PNG", Kind::Image),
            ("jpg", "JPG", Kind::Image),
            ("jpeg", "JPEG", Kind::Image),
            ("gif", "GIF", Kind::Image),
            ("webp", "WEBP", Kind::Image),
            ("bmp", "BMP", Kind::Image),
            ("svg", "SVG", Kind::Image),
            ("pdf", "PDF", Kind::BinaryDocument),
            ("docx", "DOCX", Kind::BinaryDocument),
            ("xlsx", "XLSX", Kind::BinaryDocument),
            ("pptx", "PPTX", Kind::BinaryDocument),
        ] {
            assert_kind(root, lower, kind)?;
            assert_kind(root, upper, kind)?;
        }
        Ok(())
    })
}

fn assert_kind(root: &Path, extension: &str, expected: Kind) -> TestResult {
    let path = write(root, &format!("ascii.{extension}"), b"plain ascii")?;
    super::unsupported::assert_kind_routes(root, &path, expected)?;
    assert_eq!(std::fs::read(&path)?, b"plain ascii");
    Ok(())
}

#[test]
fn unknown_extensions_are_attempted_as_text() -> TestResult {
    with_fs(|root| {
        let path = write(root, "note.unknown", b"ordinary\0text")?;
        let mut coordinator = Coordinator::new();
        assert_eq!(
            coordinator.select_filename(&path, false)?,
            Activation::Opened
        );
        assert_eq!(
            coordinator.active_host().map(|host| host.state().text),
            Some("ordinary\0text".to_owned())
        );
        Ok(())
    })
}

#[cfg(unix)]
#[test]
fn non_utf8_extension_is_not_classified_as_known_unsupported() -> TestResult {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    with_fs(|root| {
        let path = root.join(OsString::from_vec(b"file.\xff".to_vec()));
        assert_eq!(super::super::unsupported_kind(&path), None);
        match std::fs::write(&path, b"ordinary text") {
            Ok(()) => assert_non_utf8_opened(&path),
            Err(error) if cfg!(target_os = "macos") && error.raw_os_error() == Some(92) => {
                admission_nonutf8::assert_rejected(root, &path)
            }
            Err(error) => Err(error.into()),
        }
    })
}

#[cfg(unix)]
fn assert_non_utf8_opened(path: &Path) -> TestResult {
    let path = path.to_path_buf();
    let mut coordinator = Coordinator::new();
    assert_eq!(
        coordinator.select_filename(&path, false)?,
        Activation::Opened
    );
    assert_eq!(coordinator.active_path(), Some(path.as_path()));
    assert_eq!(
        coordinator.paths().collect::<Vec<_>>(),
        vec![path.as_path()]
    );
    assert_eq!(coordinator.open_count(), 1);
    assert_eq!(
        coordinator.active_host().map(|host| host.state().text),
        Some("ordinary text".to_owned())
    );
    assert_non_utf8_reuse(&mut coordinator, &path)?;
    assert_eq!(std::fs::read(&path)?, b"ordinary text");
    Ok(())
}

#[cfg(unix)]
fn assert_non_utf8_reuse(coordinator: &mut Coordinator, path: &Path) -> TestResult {
    let opened = coordinator.active_host().ok_or("opened host")?.clone();
    let before = opened.state();
    assert_eq!(coordinator.select_filename(path, true)?, Activation::Reused);
    let active = coordinator.active_host().ok_or("reused host")?;
    assert!(std::rc::Rc::ptr_eq(&opened.shared(), &active.shared()));
    assert_eq!(active.state(), before);
    Ok(())
}
