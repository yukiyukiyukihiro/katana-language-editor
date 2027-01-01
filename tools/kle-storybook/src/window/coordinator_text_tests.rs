use super::{StorybookWindowApp, coordinator_tests::app};
use crate::functional_cases::{ORIGINAL, SECONDARY};
use crate::functional_run::FunctionalRunState;
use kle_storybook_host::ActiveDocumentView;

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;
type TextObservation = Result<Option<TextSnapshot>, std::cell::BorrowError>;

const WARMUP_FRAMES: usize = 6;
const EXTERNAL_TIMER_DELAY_MS: u64 = 125;
#[path = "coordinator_text_tests/support.rs"]
mod support;
use support::{focus_and_select, render};

#[test]
fn native_text_waits_for_next_logic_and_is_forwarded_once() -> TestResult {
    let directory = tempfile::tempdir()?;
    let document = directory.path().join("document.md");
    std::fs::write(&document, ORIGINAL)?;
    std::fs::write(directory.path().join("second.md"), SECONDARY)?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    context.enable_accesskit();
    focus_and_select(&mut app, &context)?;
    let before = active_text(&app)?;
    assert_selected_document(&before)?;
    let owner = std::rc::Rc::clone(&app.host.workspace.as_ref().ok_or("workspace")?.owner);
    let (output, observations) = run_native_text(&mut app, &context, &owner);
    assert_zero_repaint(&output)?;
    output.drop_without_applying_deltas();
    assert_unmodified_during_native_pass(&observations, &before)?;
    assert_eq!(std::fs::read_to_string(&document)?, ORIGINAL);
    let _hidden = context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    let after = active_text(&app)?;
    assert_forwarded_text(&after, &before)?;
    let _hidden_again =
        context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    let repeated = active_text(&app)?;
    assert_repeated_text(&repeated, &after, &document)?;
    assert!(app.lifecycle_error.lock().map_err(|_| "slot")?.is_none());
    assert_idle_after_text(&mut app, &context)?;
    Ok(())
}

#[derive(Clone)]
struct TextSnapshot {
    text: String,
    revision: u64,
    undo_len: usize,
    anchor: usize,
    focus: usize,
    dirty: bool,
}

fn active_text(app: &StorybookWindowApp) -> TestResult<TextSnapshot> {
    let owner = std::rc::Rc::clone(&app.host.workspace.as_ref().ok_or("workspace")?.owner);
    let owner = owner.try_borrow()?;
    let ActiveDocumentView::Text { state, .. } = owner.view().active else {
        return Err("active text document missing".into());
    };
    Ok(TextSnapshot {
        text: state.text.clone(),
        revision: state.revision,
        undo_len: state.undo_len,
        anchor: state.selection.anchor(),
        focus: state.selection.focus(),
        dirty: state.dirty,
    })
}

fn assert_selected_document(state: &TextSnapshot) -> TestResult {
    assert_eq!(state.text, ORIGINAL);
    assert_eq!(state.anchor, 0);
    assert_eq!(state.focus, ORIGINAL.len());
    Ok(())
}

fn run_native_text(
    app: &mut StorybookWindowApp,
    context: &egui::Context,
    owner: &std::rc::Rc<std::cell::RefCell<kle_storybook_host::WorkspaceAppOwner>>,
) -> (egui::FullOutput, Vec<TextObservation>) {
    let mut observations = Vec::new();
    let mut raw = FunctionalRunState::input();
    raw.events
        .push(egui::Event::Text("native replacement".into()));
    let output = context.run_ui(raw, |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        observations.push(owner.try_borrow().map(|owner| match owner.view().active {
            ActiveDocumentView::Text { state, .. } => Some(TextSnapshot {
                text: state.text.clone(),
                revision: state.revision,
                undo_len: state.undo_len,
                anchor: state.selection.anchor(),
                focus: state.selection.focus(),
                dirty: state.dirty,
            }),
            _ => None,
        }));
    });
    (output, observations)
}

fn assert_zero_repaint(output: &egui::FullOutput) -> TestResult {
    let viewport = output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .ok_or("root viewport")?;
    assert_eq!(viewport.repaint_delay, std::time::Duration::ZERO);
    Ok(())
}

fn assert_unmodified_during_native_pass(
    observations: &[TextObservation],
    before: &TextSnapshot,
) -> TestResult {
    assert!(!observations.is_empty());
    for observation in observations {
        let state = observation
            .as_ref()
            .map_err(|_| "owner borrow")?
            .as_ref()
            .ok_or("active text document missing")?;
        assert_eq!(state.text, before.text);
        assert_eq!(state.revision, before.revision);
        assert_eq!(state.undo_len, before.undo_len);
        assert_eq!((state.anchor, state.focus), (before.anchor, before.focus));
        assert_eq!(state.dirty, before.dirty);
    }
    Ok(())
}

fn assert_forwarded_text(after: &TextSnapshot, before: &TextSnapshot) -> TestResult {
    assert_eq!(after.text, "native replacement");
    assert_eq!(after.undo_len, before.undo_len + 1);
    Ok(())
}

fn assert_repeated_text(
    repeated: &TextSnapshot,
    after: &TextSnapshot,
    document: &std::path::Path,
) -> TestResult {
    assert_eq!(repeated.text, after.text);
    assert_eq!(repeated.revision, after.revision);
    assert_eq!(repeated.undo_len, after.undo_len);
    assert_eq!(std::fs::read_to_string(document)?, ORIGINAL);
    Ok(())
}

fn assert_idle_after_text(app: &mut StorybookWindowApp, context: &egui::Context) -> TestResult {
    let mut last_delay = std::time::Duration::ZERO;
    for _ in 0..WARMUP_FRAMES {
        let output = render(app, context, FunctionalRunState::input());
        last_delay = output
            .viewport_output
            .get(&egui::ViewportId::ROOT)
            .ok_or("root viewport")?
            .repaint_delay;
        output.drop_without_applying_deltas();
    }
    assert!(!app.host.projection.prepared_activity());
    assert!(last_delay > std::time::Duration::ZERO);
    let _logic = context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    assert!(app.lifecycle_error.lock().map_err(|_| "slot")?.is_none());
    Ok(())
}

#[test]
fn external_timer_repaint_is_preserved_without_prepared_activity() -> TestResult {
    let directory = tempfile::tempdir()?;
    let mut app = app(directory.path())?;
    let context = egui::Context::default();
    for _ in 0..WARMUP_FRAMES {
        render(&mut app, &context, FunctionalRunState::input()).drop_without_applying_deltas();
    }
    let delay = std::time::Duration::from_millis(EXTERNAL_TIMER_DELAY_MS);
    let output = context.run_ui(FunctionalRunState::input(), |ui| {
        app.advance_native(ui.ctx());
        app.render_interactive(ui);
        ui.ctx().request_repaint_after(delay);
    });
    assert!(!app.host.projection.prepared_activity());
    let requested = output
        .viewport_output
        .get(&egui::ViewportId::ROOT)
        .ok_or("root viewport")?
        .repaint_delay;
    assert!(requested > std::time::Duration::ZERO && requested <= delay);
    output.drop_without_applying_deltas();
    let _logic = context.run_logic(&FunctionalRunState::input(), |ctx| app.advance_native(ctx));
    assert!(app.lifecycle_error.lock().map_err(|_| "slot")?.is_none());
    Ok(())
}
