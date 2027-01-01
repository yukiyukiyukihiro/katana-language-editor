use super::super::{
    TEXT, TestResult, fixture::Fixture, grant::NativeGrant, input, snapshot::Snapshot,
};
use super::schema::{Case, CaseId, Cleanup, FailureCondition};
use super::{delivery, document, files, frame::Frame, immutable, settings};

struct Prepared {
    clipboard_verified: bool,
    focus_frame: Frame,
    preparation: Frame,
    before: Snapshot,
    files: files::FileState,
}

struct Operation {
    frame: Frame,
    after: Snapshot,
    effect: delivery::Effect,
    failure_condition: Option<FailureCondition>,
}

pub(super) fn observe(
    f: &mut Fixture,
    grant: &NativeGrant,
    id: CaseId,
    cleanup: &mut Cleanup,
) -> TestResult<Case> {
    let prepared = prepare(f, grant, id)?;
    let operation = operate(f, grant, id, cleanup)?;
    operation.frame.follows(&prepared.preparation);
    assemble(f, prepared, operation, id)
}

fn operate(
    f: &mut Fixture,
    grant: &NativeGrant,
    id: CaseId,
    cleanup: &mut Cleanup,
) -> TestResult<Operation> {
    let mut failure_condition = immutable::enable(f, id, cleanup)?;
    grant.verify()?;
    let mark = f.sink_mark()?;
    let observed = f.common_frame(events(id))?;
    let effect = delivery::observe(f, mark, observed.ticket, id)?;
    let frame = Frame::observe(f, observed)?;
    let after = f.image_snapshot()?;
    immutable::after(f, &mut failure_condition)?;
    Ok(Operation {
        frame,
        after,
        effect,
        failure_condition,
    })
}

fn assemble(f: &Fixture, prepared: Prepared, op: Operation, id: CaseId) -> TestResult<Case> {
    let resulting_files = files::capture(f, &op.after)?;
    let (before, after) = document::observe(&prepared.before.document, &op.after.document, id);
    Ok(Case {
        case_id: id,
        source_path: "input.jpg",
        clipboard_verified: prepared.clipboard_verified,
        focus_frame: prepared.focus_frame,
        preparation: prepared.preparation,
        frame: op.frame,
        before,
        after,
        effect: op.effect,
        files: files::observe(prepared.files, resulting_files, id)?,
        settings: settings::observe(&prepared.before, &op.after)?,
        cleanup: Cleanup::default(),
        failure_condition: op.failure_condition,
    })
}

fn prepare(f: &mut Fixture, grant: &NativeGrant, id: CaseId) -> TestResult<Prepared> {
    let clipboard_verified = super::seed(f, grant)?;
    immutable::prepare(f, id)?;
    let focus = f.focus()?;
    let focus_frame = Frame::observe(f, focus)?;
    let initial = f.snapshot()?;
    let mark = f.sink_mark()?;
    let selection = f.frame(input::primary_a())?;
    f.applied_delivery(mark, selection.ticket)?;
    let preparation = Frame::observe(f, selection)?;
    preparation.follows(&focus_frame);
    initial.assert_selection_change(f.snapshot()?, 0, TEXT.len())?;
    let before = f.snapshot()?;
    let files = files::capture(f, &before)?;
    Ok(Prepared {
        clipboard_verified,
        focus_frame,
        preparation,
        before,
        files,
    })
}

fn events(id: CaseId) -> Vec<egui::Event> {
    let mut events = vec![egui::Event::Paste(String::new())];
    if id == CaseId::UndoConflict {
        let modifiers = egui::Modifiers {
            command: true,
            mac_cmd: true,
            ..egui::Modifiers::default()
        };
        events.extend([true, false].map(|pressed| egui::Event::Key {
            key: egui::Key::Z,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        }));
    }
    events
}
