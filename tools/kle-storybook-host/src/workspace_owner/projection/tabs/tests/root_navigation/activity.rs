#![cfg(test)]

use super::{Rc, RootCase, TestResult, WorkspaceLeaseProvider, drive};
use crate::search_navigation::rendered_root_tests::support::{render, transport::Dispatch};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
#[test]
fn empty_projection_idle_frame_has_no_activity() -> TestResult {
    let mut case = RootCase::new(None)?;
    assert_eq!(case.owner.borrow().view().raw_active_index, None);
    case.provider.reset_prepared_activity();
    let (frame, output) = render::render(&case.context, &mut case.root, Vec::new())?;
    output.drop_without_applying_deltas();
    assert!(!case.provider.prepared_activity());
    Dispatch.forward(frame)?;
    assert!(!case.provider.prepared_activity());
    Ok(())
}

#[test]
fn tab_activity_is_shared_by_clones_and_independent_providers() -> TestResult {
    let mut case = RootCase::new(Some(0))?;
    let clone = case.provider.clone();
    let other = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    case.provider.reset_prepared_activity();
    drive(&case.context, &mut case.root, Vec::new())?;
    assert!(!clone.prepared_activity());
    case.click_button("Previous tab")?;
    assert!(case.provider.prepared_activity());
    assert!(clone.prepared_activity());
    assert!(!other.prepared_activity());
    case.verify_selection(Some(2))?;
    drive(&case.context, &mut case.root, Vec::new())?;
    assert!(clone.prepared_activity());
    clone.reset_prepared_activity();
    assert!(!case.provider.prepared_activity());
    Ok(())
}

#[test]
fn tab_activity_survives_actual_discard_and_repass() -> TestResult {
    let mut case = RootCase::new(Some(0))?;
    let output = drive(&case.context, &mut case.root, Vec::new())?;
    let point = super::control_center(&output, "Previous tab")?;
    drive(
        &case.context,
        &mut case.root,
        vec![egui::Event::PointerMoved(point)],
    )?;
    pointer(&mut case, point, true)?;
    discard_once(&mut case, point)?;
    Ok(())
}

fn discard_once(case: &mut RootCase, point: egui::Pos2) -> TestResult {
    let armed = Arc::new(AtomicBool::new(true));
    let request = Arc::clone(&armed);
    let max_passes = std::num::NonZeroUsize::new(2).ok_or("invalid pass limit")?;
    case.context
        .options_mut(|options| options.max_passes = max_passes);
    case.context.on_end_pass(
        "activity discard",
        Arc::new(move |ui| {
            if request.swap(false, Ordering::SeqCst) {
                ui.ctx().request_discard("activity test");
            }
        }),
    );
    case.provider.reset_prepared_activity();
    let output = pointer(case, point, false)?;
    assert!(!armed.load(Ordering::SeqCst));
    assert_eq!(output.platform_output.num_completed_passes, 2);
    assert!(case.provider.prepared_activity());
    output.drop_without_applying_deltas();
    case.verify_selection(Some(2))
}

fn pointer(case: &mut RootCase, pos: egui::Pos2, pressed: bool) -> TestResult<egui::FullOutput> {
    drive(
        &case.context,
        &mut case.root,
        vec![egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }],
    )
}
