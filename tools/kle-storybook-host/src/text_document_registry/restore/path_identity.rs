use super::super::{
    Activation, TestResult, TextDocumentRegistry, active, same_host, with_fs, write,
};
use super::support::{Retained, assert_queue, edited_history};
use std::{fs, path::Path};

fn assert_dot_reuse(closed: &Path, reopened: &Path) -> TestResult {
    assert_eq!(closed, reopened);
    assert_ne!(closed.as_os_str(), reopened.as_os_str());
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(closed, false)?;
    registry.toggle_pin(0);
    registry.force_close(0);
    registry.activate_text(reopened, false)?;
    let host = active(&registry)?.clone();
    edited_history(&host)?;
    let before = host.state();
    assert_queue(&registry, &[(closed.to_path_buf(), true)]);
    assert_eq!(registry.restore_last_text(true)?, Some(Activation::Reused));
    assert!(same_host(&host, active(&registry)?));
    assert_eq!(active(&registry)?.state(), before);
    let raw = registry.active_path().ok_or("missing active path")?;
    assert_eq!(raw.as_os_str(), reopened.as_os_str());
    assert_ne!(raw.as_os_str(), closed.as_os_str());
    assert_eq!(registry.is_pinned(0), Some(true));
    assert_queue(&registry, &[]);
    assert_eq!(fs::read(reopened)?, b"disk");
    Ok(())
}

fn assert_parent_restore(file: &Path, alias: &Path) -> TestResult {
    assert_ne!(file, alias);
    assert_eq!(fs::canonicalize(file)?, fs::canonicalize(alias)?);
    let mut registry = TextDocumentRegistry::new();
    registry.activate_text(alias, false)?;
    registry.toggle_pin(0);
    let closed = active(&registry)?.clone();
    registry.force_close(0);
    registry.activate_text(file, false)?;
    let retained = active(&registry)?.clone();
    edited_history(&retained)?;
    let before = retained.state();
    let contents = Retained::capture(&registry)?;
    assert_eq!(registry.restore_last_text(true)?, Some(Activation::Opened));
    let restored = active(&registry)?;
    assert!(!same_host(&retained, restored));
    assert!(!same_host(&closed, restored));
    super::support::assert_fresh(restored, "disk", true);
    assert_eq!(registry.open_count(), 2);
    assert_eq!(registry.is_pinned(0), Some(true));
    assert_eq!(registry.is_pinned(1), Some(false));
    assert_eq!(retained.state(), before);
    for item in contents {
        item.assert_content(&registry)?;
    }
    assert_parent_paths(&registry, alias, file)?;
    assert_eq!(fs::read(file)?, b"disk");
    Ok(())
}

fn assert_parent_paths(registry: &TextDocumentRegistry, alias: &Path, file: &Path) -> TestResult {
    let expected = [alias.as_os_str(), file.as_os_str()];
    assert_eq!(
        registry.paths().map(Path::as_os_str).collect::<Vec<_>>(),
        expected
    );
    assert_eq!(
        registry.active_path().map(Path::as_os_str),
        Some(alias.as_os_str())
    );
    assert_queue(registry, &[]);
    Ok(())
}

#[test]
fn path_identity_and_symlink_error_preservation_regressions() -> TestResult {
    with_fs(|root| {
        let file = write(root, "A.md", b"disk")?;
        let dot = root.join(".").join("A.md");
        assert_dot_reuse(&dot, &file)?;
        assert_dot_reuse(&file, &dot)?;
        fs::create_dir(root.join("child"))?;
        let alias = root.join("child").join("..").join("A.md");
        assert_parent_restore(&file, &alias)?;
        super::typed_errors::verify_parent_alias_read_failure(&file, &alias)
    })?;
    #[cfg(unix)]
    super::path_identity_unix::verify_unix_regressions()?;
    Ok(())
}
