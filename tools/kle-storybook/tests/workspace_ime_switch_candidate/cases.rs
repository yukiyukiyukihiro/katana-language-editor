use super::{
    TestResult,
    capture::{Capture, newer_projection},
    fixture::{A_SLOT, B_SLOT, Fixture},
    input::{current_commit, delayed, idle, preedit, prepared},
};
use kle_storybook_host::{ActiveDocumentView, DocumentSelectionOutcome, SelectionIntent};

#[test]
fn i6_ime_same_binding_preedit_commit_is_real_positive() -> TestResult {
    let (fixture, mut root) = prepared()?;
    let other = fixture.hosts[B_SLOT].state();
    current_commit(&fixture, &mut root)?;
    assert_eq!(fixture.hosts[B_SLOT].state(), other);
    Ok(())
}

#[test]
fn i6_ime_switch_a_to_b_delayed_old_commit_preserves_both_hosts_and_fs() -> TestResult {
    let (mut fixture, mut root) = prepared()?;
    let old = preedit(&fixture, &mut root)?;
    let stamp = fixture.owner.borrow().binding_stamp()?;
    fixture.select(B_SLOT)?;
    assert!(!fixture.owner.borrow().accepts_binding(&stamp)?);
    let selected = Capture::new(&fixture)?;
    root.synchronize(&mut fixture.provider)?;
    let installed = idle(&mut root)?;
    newer_projection(&old, &installed);
    selected.unchanged(&fixture)?;
    delayed(&fixture, &mut root, &installed)?;
    root.synchronize(&mut fixture.provider)?;
    root.focus()?;
    let old_a = fixture.hosts[A_SLOT].state();
    current_commit(&fixture, &mut root)?;
    assert_eq!(fixture.hosts[A_SLOT].state(), old_a);
    Ok(())
}

#[test]
fn i6_ime_same_path_replacement_delayed_commit_preserves_old_and_current() -> TestResult {
    let (mut fixture, mut root) = prepared()?;
    let old = preedit(&fixture, &mut root)?;
    let stamp = fixture.owner.borrow().binding_stamp()?;
    close_active(&fixture)?;
    fixture.select(A_SLOT)?;
    assert!(!fixture.owner.borrow().accepts_binding(&stamp)?);
    let selected = Capture::new(&fixture)?;
    root.synchronize(&mut fixture.provider)?;
    let installed = idle(&mut root)?;
    newer_projection(&old, &installed);
    selected.unchanged(&fixture)?;
    delayed(&fixture, &mut root, &installed)
}

#[test]
fn i6_ime_noactive_bridge_does_not_replay_old_commit_on_b() -> TestResult {
    let (mut fixture, mut root) = prepared()?;
    let old = preedit(&fixture, &mut root)?;
    close_active(&fixture)?;
    close_active(&fixture)?;
    assert!(matches!(
        fixture.owner.borrow().view().active,
        ActiveDocumentView::None
    ));
    root.synchronize(&mut fixture.provider)?;
    let empty = idle(&mut root)?;
    newer_projection(&old, &empty);
    fixture.select(B_SLOT)?;
    root.synchronize(&mut fixture.provider)?;
    let current = idle(&mut root)?;
    newer_projection(&empty, &current);
    delayed(&fixture, &mut root, &current)
}

#[test]
fn i6_ime_unloaded_bridge_does_not_replay_old_commit_on_b() -> TestResult {
    let (mut fixture, mut root) = prepared()?;
    let old = preedit(&fixture, &mut root)?;
    select_unloaded(&fixture)?;
    root.synchronize(&mut fixture.provider)?;
    let empty = idle(&mut root)?;
    newer_projection(&old, &empty);
    fixture.select(B_SLOT)?;
    root.synchronize(&mut fixture.provider)?;
    let current = idle(&mut root)?;
    newer_projection(&empty, &current);
    delayed(&fixture, &mut root, &current)
}

#[test]
fn i6_ime_noactive_delayed_commit_preserves_removed_hosts_and_fs() -> TestResult {
    let (mut fixture, mut root) = prepared()?;
    let old = preedit(&fixture, &mut root)?;
    close_active(&fixture)?;
    close_active(&fixture)?;
    assert!(matches!(
        fixture.owner.borrow().view().active,
        ActiveDocumentView::None
    ));
    root.synchronize(&mut fixture.provider)?;
    let empty = idle(&mut root)?;
    newer_projection(&old, &empty);
    delayed(&fixture, &mut root, &empty)
}

#[test]
fn i6_ime_unloaded_delayed_commit_preserves_hosts_and_missing_file() -> TestResult {
    let (mut fixture, mut root) = prepared()?;
    let old = preedit(&fixture, &mut root)?;
    select_unloaded(&fixture)?;
    root.synchronize(&mut fixture.provider)?;
    let empty = idle(&mut root)?;
    newer_projection(&old, &empty);
    delayed(&fixture, &mut root, &empty)
}

fn close_active(fixture: &Fixture) -> TestResult {
    let index = fixture
        .owner
        .borrow()
        .view()
        .raw_active_index
        .ok_or("active index")?;
    fixture
        .owner
        .borrow_mut()
        .force_close_document(index)?
        .binding_epoch?;
    Ok(())
}

fn select_unloaded(fixture: &Fixture) -> TestResult {
    let missing = fixture.directory.path().join("missing-ime-document.md");
    let mut owner = fixture.owner.borrow_mut();
    owner
        .select_document(&missing, SelectionIntent::Background)?
        .binding_epoch?;
    let report = owner.select_document(&missing, SelectionIntent::Foreground)?;
    report.binding_epoch?;
    assert!(matches!(
        report.outcome.outcome,
        DocumentSelectionOutcome::RetainedUnloaded(_)
    ));
    assert_eq!(
        owner.view().active,
        ActiveDocumentView::Unloaded { path: missing }
    );
    Ok(())
}
