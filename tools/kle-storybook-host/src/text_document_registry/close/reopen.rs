use super::super::{TestResult, active, edit, same_host, with_fs, write};
use crate::TextDocumentRegistry;
use katana_language_editor::editing::ByteSelection;
use std::fs;

#[test]
fn dirty_close_keeps_old_rc_and_reopen_reads_disk_into_a_fresh_host() -> TestResult {
    with_fs(|root| {
        let path = write(root, "dirty.md", b"disk")?;
        let mut registry = TextDocumentRegistry::new();
        registry.activate_text(&path, false)?;
        let old = active(&registry)?.clone();
        edit(&old, "memory", ByteSelection::new(4, 1))?;
        let old_state = old.state();
        assert!(old_state.dirty);
        assert_eq!(registry.force_close(0), Some(path.clone()));
        assert_eq!(fs::read(&path)?, b"disk");
        assert_eq!(old.state(), old_state);
        registry.activate_text(&path, false)?;
        let reopened = active(&registry)?;
        assert!(!same_host(&old, reopened));
        assert_eq!(reopened.state().text, "disk");
        Ok(())
    })
}
