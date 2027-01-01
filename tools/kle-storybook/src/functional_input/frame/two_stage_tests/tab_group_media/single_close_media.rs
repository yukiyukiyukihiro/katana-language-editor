#![cfg(test)]

use super::{Fixture, FunctionalRunState, TestResult, assert_media, evidence, tab_close_input};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use crate::functional_input::ObservedFrame;
use kle_storybook_host::{ActiveDocumentView, DocumentSelectionOutcome, SelectionIntent};

const FIRST: &str = "document.md";
const RETAINED: &str = "second.md";
const STAGES: [&str; 3] = ["input", "applied", "settled"];

#[test]
fn storybook_single_close_records_reselected_document_media() -> TestResult {
    let mut fixture = setup()?;
    let before = evidence::checked_saved_session_bytes(&fixture)?;
    let output = evidence::Output::new_with("KLE_SINGLE_CLOSE_EVIDENCE_DIR")?;
    let input = tab_close_input::choose(&mut fixture, FIRST, "Close")?;
    let queued = fixture.owner.try_borrow()?.pending_tab_close_identity();
    assert!(queued.is_some());
    assert_eq!(evidence::checked_saved_session_bytes(&fixture)?, before);
    assert_editor(&input, ORIGINAL)?;
    capture(&fixture, &output, input, STAGES[0])?;

    advance(&mut fixture, &output, STAGES[1])?;
    let after = evidence::checked_saved_session_bytes(&fixture)?;
    assert_ne!(before, after);
    advance(&mut fixture, &output, STAGES[2])?;
    assert_eq!(evidence::checked_saved_session_bytes(&fixture)?, after);
    assert_sources(&fixture)?;
    evidence::assert_sequence(output.path(), &STAGES)?;
    output.write_snapshots(&before, &after)
}

fn setup() -> TestResult<Fixture> {
    let mut fixture = Fixture::new()?;
    let retained = fixture.root.join(RETAINED);
    let operation = fixture
        .owner
        .try_borrow_mut()?
        .select_document(&retained, SelectionIntent::Background)?;
    operation.binding_epoch?;
    assert!(matches!(
        operation.outcome.outcome,
        DocumentSelectionOutcome::AppendedUnloaded
    ));
    assert!(
        !operation
            .outcome
            .append_save
            .ok_or("background append was not saved")??
            .has_failed()
    );
    fixture.host.input_events(Vec::new())?;
    assert_initial_view(&fixture)?;
    Ok(fixture)
}

fn assert_initial_view(fixture: &Fixture) -> TestResult {
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    let [first, second] = view.documents.as_slice() else {
        return Err("expected the active tab and the background tab".into());
    };
    assert_eq!(first.path, fixture.root.join(FIRST));
    assert!(first.loaded);
    assert_eq!(second.path, fixture.root.join(RETAINED));
    assert!(!second.loaded);
    assert_eq!(view.raw_active_index, Some(0));
    Ok(())
}

fn assert_sources(fixture: &Fixture) -> TestResult {
    for (name, text) in [(FIRST, ORIGINAL), (RETAINED, SECONDARY)] {
        assert_eq!(std::fs::read(fixture.root.join(name))?, text.as_bytes());
    }
    Ok(())
}

fn advance(fixture: &mut Fixture, output: &evidence::Output, stage: &str) -> TestResult {
    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let retained = fixture.root.join(RETAINED);
    let owner = fixture.owner.try_borrow()?;
    let view = owner.view();
    assert!(owner.pending_tab_close_identity().is_none());
    let [tab] = view.documents.as_slice() else {
        return Err("expected only the retained tab".into());
    };
    assert_eq!(tab.path, retained);
    assert!(tab.loaded);
    assert!(
        matches!(view.active, ActiveDocumentView::Text { path, state }
        if path == retained && state.text == SECONDARY && !state.dirty)
    );
    assert_editor(&frame, SECONDARY)?;
    capture(fixture, output, frame, stage)
}

fn assert_editor(frame: &ObservedFrame<()>, text: &str) -> TestResult {
    let tree = frame
        .accesskit
        .as_ref()
        .ok_or("editor frame has no AX tree")?;
    assert!(tree.nodes.iter().any(|(_, node)| {
        node.role() == egui::accesskit::Role::MultilineTextInput && node.value() == Some(text)
    }));
    Ok(())
}

fn capture(
    fixture: &Fixture,
    output: &evidence::Output,
    frame: ObservedFrame<()>,
    stage: &str,
) -> TestResult {
    assert_eq!(
        frame
            .write_artifact(&fixture.host, output.path(), stage)?
            .stage_id(),
        stage
    );
    assert_media(output.path(), stage)
}
