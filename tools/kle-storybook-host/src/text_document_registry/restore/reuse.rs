use super::super::{
    Activation, TestResult, TextDocumentRegistry, active, same_host, with_fs, write,
};
use super::support::{Retained, assert_queue, edited_history};
use std::{fs, path::Path};

fn verify_reuse(root: &Path, delete: bool, read_only: bool) -> TestResult {
    let path = write(root, "same.md", b"disk")?;
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(&path, !read_only)?;
    registry.force_close(0);
    registry.activate_text(&path, read_only)?;
    let host = active(&registry)?.clone();
    if !read_only {
        edited_history(&host)?;
    }
    let before = host.state();
    if delete {
        fs::remove_file(&path)?;
    } else {
        fs::write(&path, b"replacement")?;
    }
    assert_eq!(
        registry.restore_last_text(!read_only)?,
        Some(Activation::Reused)
    );
    assert!(same_host(&host, active(&registry)?));
    assert_eq!(active(&registry)?.state(), before);
    assert_eq!(registry.is_pinned(0), Some(false));
    assert_queue(&registry, &[]);
    assert_disk_after_reuse(&path, delete)
}

fn assert_disk_after_reuse(path: &Path, delete: bool) -> TestResult {
    if delete {
        assert!(!path.try_exists()?);
    } else {
        assert_eq!(fs::read(path)?, b"replacement");
    }
    Ok(())
}

pub(super) fn verify_deleted_and_replaced_reuse() -> TestResult {
    for (delete, read_only) in [(true, false), (true, true), (false, false), (false, true)] {
        with_fs(|root| verify_reuse(root, delete, read_only))?;
    }
    Ok(())
}

fn seed_duplicate_queue(registry: &mut TextDocumentRegistry, path: &Path) -> TestResult {
    registry.activate_text(path, false)?;
    registry.force_close(0);
    registry.activate_text(path, false)?;
    registry.toggle_pin(0);
    registry.force_close(0);
    assert_queue(
        registry,
        &[(path.to_path_buf(), false), (path.to_path_buf(), true)],
    );
    Ok(())
}

fn assert_duplicate_pin_layout(registry: &TextDocumentRegistry, root: &Path, pin: bool) {
    let expected = [root.join("P.md"), root.join("X.md"), root.join("B.md")];
    assert_eq!(
        registry.paths().map(Path::as_os_str).collect::<Vec<_>>(),
        expected
            .iter()
            .map(|path| path.as_os_str())
            .collect::<Vec<_>>()
    );
    assert_eq!(registry.is_pinned(0), Some(true));
    assert_eq!(registry.is_pinned(1), Some(pin));
    assert_eq!(registry.is_pinned(2), Some(false));
}

pub(super) fn verify_duplicate_entries() -> TestResult {
    with_fs(|root| {
        let path = write(root, "X.md", b"disk")?;
        let mut registry = TextDocumentRegistry::new();
        seed_duplicate_queue(&mut registry, &path)?;
        registry.activate_text(&write(root, "P.md", b"P")?, false)?;
        registry.toggle_pin(0);
        registry.activate_text(&write(root, "B.md", b"B")?, true)?;
        let retained = Retained::capture(&registry)?;
        assert_eq!(registry.restore_last_text(false)?, Some(Activation::Opened));
        let restored = active(&registry)?.clone();
        edited_history(&restored)?;
        let before = restored.state();
        assert_duplicate_pin_layout(&registry, root, true);
        assert_queue(&registry, &[(path.clone(), false)]);
        assert_eq!(registry.restore_last_text(true)?, Some(Activation::Reused));
        assert!(same_host(&restored, active(&registry)?));
        assert_eq!(active(&registry)?.state(), before);
        assert_duplicate_pin_layout(&registry, root, false);
        assert_eq!(
            registry.active_path().map(Path::as_os_str),
            Some(path.as_os_str())
        );
        assert_eq!(registry.restore_last_text(false)?, None);
        assert_duplicate_retained(&registry, &retained, &path)
    })
}

fn assert_duplicate_retained(
    registry: &TextDocumentRegistry,
    retained: &[Retained],
    path: &Path,
) -> TestResult {
    for item in retained {
        item.assert_content(registry)?;
    }
    assert_queue(registry, &[]);
    assert_eq!(fs::read(path)?, b"disk");
    Ok(())
}
