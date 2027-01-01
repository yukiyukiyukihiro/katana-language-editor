use super::HostEffectApplier;
use crate::{FunctionalEditorHost, HostError, event_batch::EventBatch, projection::LeaseFactory};
use katana_ui_core::{
    atom::TextAreaEvent,
    molecule::command_chrome::CommandChromeToolbarEvent,
    text_surface::{TextSurfaceEvent, TextSurfaceScrollRequest, TextSurfaceScrollRequestRejection},
};

mod files;
mod fixture;
mod journal_transaction;
mod search;

use fixture::{apply, batch, command, gutter, pending};
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn readonly_gutter_and_matching_rejection_preserve_document_and_notice() -> TestResult {
    let host = FunctionalEditorHost::with_document("a\nb\n", true)?;
    *host.effect_error_slot().borrow_mut() = Some("existing rejection".into());
    let before = host.state();
    apply(&host, batch(vec![gutter(1)]))?;
    let token = pending(&host)?.token;
    apply(
        &host,
        batch(vec![TextSurfaceEvent::ScrollRequestRejected {
            token,
            reason: TextSurfaceScrollRequestRejection::LogicalRowNotFound,
        }]),
    )?;
    assert_eq!(host.state(), before);
    assert_eq!(
        host.last_effect_error().as_deref(),
        Some("existing rejection")
    );
    assert_eq!(host.shared().borrow().search_navigation.pending(), None);
    Ok(())
}

#[test]
fn unknown_command_rolls_back_gutter_without_rolling_back_process_issuer() -> TestResult {
    let host = FunctionalEditorHost::with_document("a\nb", false)?;
    let before = host.state();
    let mut events = batch(vec![gutter(1)]);
    events.toolbar.push(command("unknown-gutter-regression"));
    assert!(matches!(
        apply(&host, events),
        Err(HostError::UnsupportedEvent)
    ));
    assert_eq!(host.state(), before);
    assert_eq!(host.shared().borrow().search_navigation.pending(), None);
    Ok(())
}

#[test]
fn old_document_and_projection_batches_do_not_issue_navigation() -> TestResult {
    let host = FunctionalEditorHost::with_document("a\nb", false)?;
    let shared = host.shared();
    let revision = host.state().revision;
    let before = host.state();
    let stale_edit =
        HostEffectApplier::apply_batch(&shared, revision + 1, 0, batch(vec![gutter(1)]));
    assert!(matches!(stale_edit, Err(HostError::StaleRevision { .. })));
    let stale_projection =
        HostEffectApplier::apply_batch(&shared, revision, 1, batch(vec![gutter(1)]));
    assert!(matches!(stale_projection, Err(HostError::StaleProjection)));
    assert_eq!(host.state(), before);
    assert_eq!(shared.borrow().search_navigation.pending(), None);
    Ok(())
}

#[test]
fn mixed_text_mutation_invalidates_the_old_frame_gutter_request() -> TestResult {
    let host = FunctionalEditorHost::with_document("a\nb", false)?;
    apply(
        &host,
        batch(vec![
            gutter(1),
            TextSurfaceEvent::TextArea(TextAreaEvent::Change("changed".into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: 7,
                selection_end: 7,
            },
        ]),
    )?;
    assert_eq!(host.state().text, "changed");
    assert_eq!(host.state().undo_len, 1);
    assert_eq!(host.shared().borrow().search_navigation.pending(), None);
    Ok(())
}
