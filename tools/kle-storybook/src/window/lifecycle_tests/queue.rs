use super::{
    DOCUMENT_COUNT, Fixture, MIDDLE_PENDING_INDEX, OPEN_QUEUE_INPUT_INDICES, TestResult, input,
};
use crate::host_types_runtime::host_workspace::diagnostics::PrimaryFailure;
use crate::root_runtime::{AppDomainError, RawDebugError, StorybookForwardError};
use crate::window::exit::WindowLifecycleFailure;
use kle_storybook_host::{StagedForwardError, WorkspaceProjectionError};
use std::path::PathBuf;

const DUPLICATE_QUEUE_POLL_COUNT: usize = 3;
const DUPLICATE_QUEUE_DOCUMENT_COUNT: usize = 4;

type CallbackResult = TestResult<(usize, Vec<PathBuf>)>;

#[test]
fn three_queue_items_pop_once_per_real_frame_including_discarded_passes() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.enqueue(OPEN_QUEUE_INPUT_INDICES)?;
    assert_eq!(fixture.pending()?, fixture.paths[2..DOCUMENT_COUNT]);
    let context = egui::Context::default();
    let warmup = context.run_ui(input(), |_| {});
    warmup.drop_without_applying_deltas();
    for index in 2..DOCUMENT_COUNT {
        assert_one_discarded_ticket(&fixture.frame(&context, true)?);
        assert_eq!(fixture.poll_count(), index - 1);
        assert_eq!(fixture.pending()?, fixture.paths[index + 1..]);
        fixture.assert_last_repaint(true)?;
    }
    assert_eq!(
        fixture.popped()?,
        fixture.paths[2..DOCUMENT_COUNT]
            .iter()
            .cloned()
            .map(Some)
            .collect::<Vec<_>>()
    );
    fixture.frame(&context, false)?;
    fixture.assert_last_repaint(false)?;
    fixture.assert_persisted_opaque()?;
    Ok(())
}

#[test]
fn direct_owner_mutation_between_passes_rejects_stale_history_projection() -> TestResult {
    let mut fixture = Fixture::new()?;
    let context = egui::Context::default();
    let mut callback_results = Vec::new();
    let mut enqueued = false;
    let output = context.run_ui(input(), |ui| {
        callback_results.push(post_projection_action(&mut fixture, ui, &mut enqueued));
    });
    output.drop_without_applying_deltas();
    assert!(callback_results.len() >= 2);
    assert_callback_results(callback_results, &fixture.paths[2..DOCUMENT_COUNT])?;
    let polls_before_rejected_flush = fixture.poll_count();
    let pending_before_rejected_flush = fixture.pending()?;
    let _logic = context.run_logic(&input(), |ctx| fixture.app.advance_native(ctx));
    let lifecycle_error = fixture.app.lifecycle_error.lock();
    let error = lifecycle_error
        .as_ref()
        .map_err(|_| "lifecycle error slot")?
        .as_ref()
        .ok_or("direct mid-pass owner mutation was not rejected")?;
    assert_stale_history_projection(error)?;
    drop(lifecycle_error);
    assert_eq!(fixture.poll_count(), polls_before_rejected_flush);
    assert_eq!(fixture.pending()?, pending_before_rejected_flush);
    assert_eq!(fixture.popped()?, vec![None]);
    Ok(())
}

fn assert_stale_history_projection(error: &WindowLifecycleFailure) -> TestResult {
    let WindowLifecycleFailure::Host(error) = error else {
        return Err(format!("expected host failure, got {error:?}").into());
    };
    let PrimaryFailure::Domain(AppDomainError::WorkspaceHistory(error)) = &error.0.primary else {
        return Err(format!("expected workspace history failure, got {error:?}").into());
    };
    let error = error
        .downcast_ref::<RawDebugError<StagedForwardError<StorybookForwardError>>>()
        .ok_or("expected staged forwarding failure")?;
    assert!(matches!(
        error.raw(),
        StagedForwardError::Projection(WorkspaceProjectionError::StaleHistoryProjection {
            owner,
            host
        }) if owner != host
    ));
    Ok(())
}

#[test]
fn completed_discarded_frame_allows_enqueue_for_next_frame() -> TestResult {
    let mut fixture = Fixture::new()?;
    let context = egui::Context::default();

    assert_one_discarded_ticket(&fixture.frame(&context, true)?);
    assert_eq!(fixture.poll_count(), 1);
    assert_eq!(fixture.popped()?, vec![None]);

    fixture.enqueue(OPEN_QUEUE_INPUT_INDICES)?;
    assert_eq!(fixture.pending()?, fixture.paths[2..DOCUMENT_COUNT]);

    assert_one_discarded_ticket(&fixture.frame(&context, true)?);
    assert_eq!(fixture.poll_count(), 2);
    assert_eq!(
        fixture.popped()?,
        vec![None, Some(fixture.paths[2].clone())]
    );
    assert_eq!(
        fixture.pending()?,
        fixture.paths[MIDDLE_PENDING_INDEX..DOCUMENT_COUNT]
    );
    Ok(())
}

fn assert_one_discarded_ticket(passes: &[u64]) {
    assert!(passes.len() >= 2);
    assert!(passes.iter().all(|ticket| *ticket == passes[0]));
}

#[test]
fn duplicate_existing_queue_entry_is_still_popped_and_repainted() -> TestResult {
    let mut fixture = Fixture::new()?;
    fixture.enqueue(&[1, 2, 2, MIDDLE_PENDING_INDEX])?;
    let context = egui::Context::default();
    for _ in 0..DUPLICATE_QUEUE_POLL_COUNT {
        fixture.frame(&context, false)?;
        fixture.assert_last_repaint(true)?;
    }
    assert_eq!(
        fixture.popped()?,
        vec![
            Some(fixture.paths[2].clone()),
            Some(fixture.paths[2].clone()),
            Some(fixture.paths[MIDDLE_PENDING_INDEX].clone())
        ]
    );
    assert_eq!(
        fixture.owner()?.view().documents.len(),
        DUPLICATE_QUEUE_DOCUMENT_COUNT
    );
    Ok(())
}

fn post_projection_action(
    fixture: &mut Fixture,
    ui: &mut egui::Ui,
    enqueued: &mut bool,
) -> CallbackResult {
    fixture.app.advance_native(ui.ctx());
    fixture.app.render_interactive(ui);
    if !*enqueued {
        fixture.enqueue(OPEN_QUEUE_INPUT_INDICES)?;
        *enqueued = true;
        ui.ctx()
            .request_discard("post-projection enqueue must wait for next ticket");
    }
    Ok((fixture.poll_count(), fixture.pending()?))
}

fn assert_callback_results(results: Vec<CallbackResult>, expected: &[PathBuf]) -> TestResult {
    for result in results {
        let (poll_count, pending) = result?;
        assert_eq!(poll_count, 1);
        assert_eq!(pending, expected);
    }
    Ok(())
}
