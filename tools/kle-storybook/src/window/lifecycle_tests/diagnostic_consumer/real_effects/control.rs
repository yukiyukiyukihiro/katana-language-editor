use super::{RawDebugError, RealEffects, StorybookGenericRootForwarder, TestResult, input};
use katana_ui_core::egui::text_command_surface::{
    EguiTextCommandSurfaceHostRootFrame, KucOpaqueTextSelectionContinuation,
    KucTextSelectionContinuationError,
};

mod frames;
use frames::{current_frame, owner_state};

type SelectionAdvance =
    Result<Option<KucOpaqueTextSelectionContinuation>, KucTextSelectionContinuationError>;

/* WHY: 公開continuationが五段階の完了を要求するため、反復数と最終判定を同じ契約へ結ぶ。 */
const SELECTION_TRACE_STEP_COUNT: usize = 5;
const SELECTION_TRACE_FINAL_STEP: usize = SELECTION_TRACE_STEP_COUNT - 1;

#[derive(Clone, Copy, Debug)]
enum LeaseMode {
    SameLease,
    SynchronizeEachFrame,
}

#[derive(Debug)]
struct ControlReport {
    completed_steps: usize,
    final_advance_closed: bool,
    effects_forwarded: bool,
    final_owner_selection_nonempty: bool,
    document_unchanged: bool,
}

impl ControlReport {
    fn healthy(&self) -> bool {
        self.completed_steps == SELECTION_TRACE_STEP_COUNT
            && self.final_advance_closed
            && self.effects_forwarded
            && self.final_owner_selection_nonempty
            && self.document_unchanged
    }
}

#[test]
fn actual_selection_same_lease_and_per_frame_sync_control_integration() {
    /* WHY: 一方の失敗で他方の実観測を失わないよう、両結果を回収してからassertする。 */
    let same_lease = run_control(LeaseMode::SameLease);
    let synchronized = run_control(LeaseMode::SynchronizeEachFrame);
    eprintln!("selection control same_lease={same_lease:?} synchronized={synchronized:?}");
    assert!(
        same_lease.as_ref().is_ok_and(ControlReport::healthy)
            && synchronized.as_ref().is_ok_and(ControlReport::healthy),
        "both real KUC controls must establish nonempty selection and floating output"
    );
}

fn run_control(mode: LeaseMode) -> TestResult<ControlReport> {
    run_repeated_control(mode, 1)
}

#[test]
fn repeated_pointer_selection_keeps_floating_output_on_both_leases() {
    let same_lease = run_repeated_control(LeaseMode::SameLease, 2);
    let synchronized = run_repeated_control(LeaseMode::SynchronizeEachFrame, 2);
    assert!(
        same_lease.as_ref().is_ok_and(ControlReport::healthy)
            && synchronized.as_ref().is_ok_and(ControlReport::healthy),
        "repeated KUC pointer selection must retain floating output: same={same_lease:?}, synchronized={synchronized:?}"
    );
}

fn run_repeated_control(mode: LeaseMode, repetitions: usize) -> TestResult<ControlReport> {
    let directory = tempfile::tempdir()?;
    let mut source = RealEffects::new(directory.path())?;
    let before = owner_state(&source)?;
    let disk_before = std::fs::read(directory.path().join("document.md"))?;
    if before.text != kle_storybook_host::INITIAL_DOCUMENT {
        return Err("selection control requires the unchanged default bootstrap document".into());
    }
    let mut report = drive_repetitions(&mut source, mode, repetitions)?;
    let after = owner_state(&source)?;
    report.final_owner_selection_nonempty = after.selection.anchor() != after.selection.focus();
    report.document_unchanged = after.text == before.text
        && after.revision == before.revision
        && after.dirty == before.dirty
        && std::fs::read(directory.path().join("document.md"))? == disk_before;
    Ok(report)
}

fn drive_repetitions(
    source: &mut RealEffects,
    mode: LeaseMode,
    repetitions: usize,
) -> TestResult<ControlReport> {
    let mut last = None;
    for _ in 0..repetitions {
        let frame = current_frame(source, mode, input())?;
        frame
            .forward_events_once(&mut StorybookGenericRootForwarder::default())
            .map_err(RawDebugError::new)?;
        let trace = frame.interaction_locator().begin_text_selection()?;
        let report = drive_steps(source, mode, trace)?;
        let complete = report.completed_steps == SELECTION_TRACE_STEP_COUNT
            && report.final_advance_closed
            && report.effects_forwarded;
        last = Some(report);
        if !complete {
            break;
        }
    }
    last.ok_or_else(|| "selection trace repetitions must be nonempty".into())
}

fn drive_steps(
    source: &mut RealEffects,
    mode: LeaseMode,
    trace: KucOpaqueTextSelectionContinuation,
) -> TestResult<ControlReport> {
    let mut current = Some(trace);
    let mut report = ControlReport {
        completed_steps: 0,
        final_advance_closed: false,
        effects_forwarded: true,
        final_owner_selection_nonempty: false,
        document_unchanged: false,
    };
    for step in 0..SELECTION_TRACE_STEP_COUNT {
        let Some(trace) = current.take() else {
            eprintln!("selection control mode={mode:?} step={step} continuation unavailable");
            continue;
        };
        current = observe_step(source, mode, step, trace, &mut report)?;
    }
    Ok(report)
}

fn observe_step(
    source: &mut RealEffects,
    mode: LeaseMode,
    step: usize,
    mut trace: KucOpaqueTextSelectionContinuation,
    report: &mut ControlReport,
) -> TestResult<Option<KucOpaqueTextSelectionContinuation>> {
    let mut raw = input();
    trace.apply_to_raw_input_once(&mut raw)?;
    eprintln!(
        "selection control mode={mode:?} step={step} raw_events={:?}",
        raw.events
    );
    let frame = current_frame(source, mode, raw)?;
    let (forwarded, advance) = advance_step(source, mode, step, &frame, trace);
    report.completed_steps += 1;
    report.effects_forwarded &= forwarded;
    match advance {
        Ok(next) => {
            report.final_advance_closed = step == SELECTION_TRACE_FINAL_STEP && next.is_none();
            Ok(next)
        }
        Err(error) => Err(error.into()),
    }
}

fn advance_step(
    source: &RealEffects,
    mode: LeaseMode,
    step: usize,
    frame: &EguiTextCommandSurfaceHostRootFrame,
    trace: KucOpaqueTextSelectionContinuation,
) -> (bool, SelectionAdvance) {
    let forwarded = frame.forward_events_once(&mut StorybookGenericRootForwarder::default());
    let owner = owner_state(source);
    let advance = trace.advance(frame.interaction_locator());
    eprintln!(
        "selection control mode={mode:?} step={step} presentation_revision={} state_revision={} forward={forwarded:?} owner={owner:?} advance={:?}",
        frame.record().presentation_revision(),
        frame.record().state_revision(),
        advance
            .as_ref()
            .map(|next| next.as_ref().map(|_| "continue")),
    );
    (forwarded.is_ok() && owner.is_ok(), advance)
}
