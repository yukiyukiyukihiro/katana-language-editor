use super::{CaseFixture, TestResult};
use crate::functional_cases::{ExpectedDocument, ORIGINAL};
use crate::functional_input::InputFailure;
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::text_command_surface::{
    KucInteractionActionClass, KucInteractionLocator, KucInteractionLocatorError,
    KucInteractionSelector,
};
use std::{
    num::NonZeroUsize,
    sync::{
        Arc,
        atomic::{AtomicU64, AtomicUsize, Ordering},
    },
};

#[test]
fn empty_discarded_frame_inspects_the_final_pass_once_without_document_changes() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    let context = fixture.host.functional_context()?;
    let passes = install_first_pass_discard(&context)?;
    let mut callbacks = 0;

    let frame = fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |_| {
            callbacks += 1;
            Ok(context.cumulative_pass_nr())
        })?;

    assert_final_pass(&passes, frame.value);
    assert_eq!(callbacks, 1, "final-pass inspector must run exactly once");
    fixture.host.expect_document(
        "empty discarded multipass frame",
        &fixture.root,
        ExpectedDocument::INITIAL,
    )?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()?;
    Ok(())
}

#[test]
fn discarded_search_shortcut_toggles_once_after_final_pass() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    let context = fixture.host.functional_context()?;
    let passes = install_first_pass_discard(&context)?;
    let mut input = FunctionalRunState::input();
    input.events = vec![egui::Event::Key {
        key: egui::Key::F,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::COMMAND,
    }];
    let observed = fixture
        .host
        .input_observed_frame(input, |_| Ok(context.cumulative_pass_nr()))?;
    assert_final_pass(&passes, observed.value);
    assert!(fixture.host.observe_search()?.visible);
    fixture.host.input_events(Vec::new())?;
    assert!(fixture.host.observe_search()?.visible);
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    Ok(())
}

#[test]
fn discarded_replacement_inspects_final_undo_locator_and_preserves_disk() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.input_focus_text()?;
    fixture
        .host
        .input_events(FunctionalRunState::select_all())?;

    let context = fixture.host.functional_context()?;
    let passes = install_first_pass_discard(&context)?;
    let (observed, callbacks) = replace_on_final_pass(&mut fixture, &context)?;
    assert_final_pass(&passes, observed);
    assert_eq!(callbacks, 1, "final-pass inspector must run exactly once");
    fixture.host.expect_document(
        "discarded Japanese replacement",
        &fixture.root,
        ExpectedDocument::new("日本語⭐️", (15, 15), 2, (1, 0), true),
    )?;
    assert_fresh_undo(&mut fixture)?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()?;
    Ok(())
}

fn assert_fresh_undo(fixture: &mut CaseFixture) -> TestResult {
    let mut fresh_callbacks = 0;
    fixture
        .host
        .input_observed_frame(FunctionalRunState::input(), |locator| {
            fresh_callbacks += 1;
            probe_undo(locator).map_err(InputFailure::Locator)?;
            Ok(())
        })?;
    assert_eq!(fresh_callbacks, 1, "fresh-frame inspector must run once");
    Ok(())
}

fn replace_on_final_pass(
    fixture: &mut CaseFixture,
    context: &egui::Context,
) -> Result<(u64, usize), Box<dyn std::error::Error>> {
    let mut callbacks = 0;
    let mut input = FunctionalRunState::input();
    input.events = vec![egui::Event::Text("日本語⭐️".into())];
    let frame = fixture.host.input_observed_frame(input, |locator| {
        callbacks += 1;
        assert!(matches!(
            probe_undo(locator),
            Err(KucInteractionLocatorError::Disabled)
        ));
        Ok(context.cumulative_pass_nr())
    })?;
    Ok((frame.value, callbacks))
}

#[derive(Default)]
struct PassLog {
    first: AtomicU64,
    last: AtomicU64,
    count: AtomicUsize,
}

fn install_first_pass_discard(
    context: &egui::Context,
) -> Result<Arc<PassLog>, Box<dyn std::error::Error>> {
    let passes = Arc::new(PassLog::default());
    let max_passes = NonZeroUsize::new(2).ok_or("nonzero pass limit")?;
    context.options_mut(|options| options.max_passes = max_passes);
    context.add_plugin(DiscardFirstPass {
        passes: Arc::clone(&passes),
    });
    Ok(passes)
}

struct DiscardFirstPass {
    passes: Arc<PassLog>,
}

impl egui::plugin::Plugin for DiscardFirstPass {
    fn debug_name(&self) -> &'static str {
        "functional multipass test"
    }

    fn on_begin_pass(&mut self, ui: &mut egui::Ui) {
        let pass = ui.ctx().cumulative_pass_nr();
        self.passes.last.store(pass, Ordering::SeqCst);
        if self.passes.count.fetch_add(1, Ordering::SeqCst) == 0 {
            self.passes.first.store(pass, Ordering::SeqCst);
            ui.ctx().request_discard("functional multipass regression");
        }
    }
}

fn assert_final_pass(passes: &PassLog, inspected: u64) {
    assert_eq!(passes.count.load(Ordering::SeqCst), 2);
    let last = passes.last.load(Ordering::SeqCst);
    assert_eq!(last, passes.first.load(Ordering::SeqCst) + 1);
    assert_eq!(
        inspected,
        last + 1,
        "inspector ran before the final pass completed"
    );
}

fn probe_undo(locator: &KucInteractionLocator) -> Result<(), KucInteractionLocatorError> {
    locator
        .begin_click(KucInteractionSelector::new(
            "undo",
            KucInteractionActionClass::Toolbar,
        ))
        .map(|_| ())
}
