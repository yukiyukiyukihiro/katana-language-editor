use super::*;
use crate::search_navigation::{ScrollBinding, delivery::Receipt};
use std::rc::Rc;

const DIRTY_TEXT: &str = "a\nb\nchanged";

fn dirty(host: &FunctionalEditorHost) -> TestResult {
    apply(
        host,
        batch(vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change(DIRTY_TEXT.into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: 0,
                selection_end: 0,
            },
        ]),
    )?;
    Ok(())
}

fn rejected_navigation(host: &FunctionalEditorHost) -> TestResult {
    apply(host, batch(vec![gutter(1)]))?;
    let event = TextSurfaceEvent::ScrollRequestRejected {
        token: pending(host)?.token,
        reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
    };
    host.shared()
        .borrow()
        .search_navigation
        .delivery_view()
        .capture(&[event])
        .reject();
    Ok(())
}

fn receipts(host: &FunctionalEditorHost) -> Vec<Rc<Receipt>> {
    host.shared()
        .borrow()
        .search_navigation
        .clone()
        .plan_recovery(ScrollBinding::Standalone)
}

#[test]
fn failed_real_save_preserves_navigation_recovery_and_document() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    std::fs::write(&path, "a\nb")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    dirty(&host)?;
    rejected_navigation(&host)?;
    let before = host.state();
    let request = pending(&host)?;
    let records = receipts(&host);
    assert_eq!(records.len(), 1);
    std::fs::write(&path, "external change")?;
    let mut save = batch(Vec::new());
    save.toolbar.push(command("save"));
    assert!(apply(&host, save).is_err());
    assert_eq!(host.state(), before);
    assert_eq!(pending(&host)?, request);
    let after = receipts(&host);
    assert_eq!(after.len(), 1);
    assert!(Rc::ptr_eq(&records[0], &after[0]));
    assert_eq!(std::fs::read(&path)?, b"external change");
    apply(&host, batch(Vec::new()))?;
    assert!(receipts(&host).is_empty());
    assert_eq!(host.shared().borrow().search_navigation.pending(), None);
    Ok(())
}

#[test]
fn successful_real_save_commits_recovery_without_detaching_old_port() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    std::fs::write(&path, "a\nb")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    dirty(&host)?;
    rejected_navigation(&host)?;
    let old_port = host.shared().borrow().search_navigation.delivery_view();
    let old_token = pending(&host)?.token;
    let mut save = batch(Vec::new());
    save.toolbar.push(command("save"));
    apply(&host, save)?;
    assert!(receipts(&host).is_empty());
    assert_eq!(host.shared().borrow().search_navigation.pending(), None);
    old_port
        .capture(&[TextSurfaceEvent::ScrollRequestRejected {
            token: old_token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }])
        .reject();
    assert_eq!(receipts(&host).len(), 1);
    apply(&host, batch(vec![gutter(0)]))?;
    assert!(receipts(&host).is_empty());
    assert_eq!(std::fs::read_to_string(&path)?, DIRTY_TEXT);
    assert!(host.shared().borrow().search_navigation.pending().is_some());
    Ok(())
}
