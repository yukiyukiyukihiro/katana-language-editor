use super::{ObservedFrame, TestResult, frame, host, read};
use crate::host_types::StorybookHost;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

#[test]
fn discarded_pass_has_no_receipt_and_final_media_uses_actual_forwarding() -> TestResult {
    let (_workspace, mut host) = host()?;
    let context = host.functional_context()?;
    configure_discarded_passes(&context)?;
    let completed = observe_completed_passes(&context);
    let candidate = frame(&mut host)?;
    assert_candidate(&candidate, &completed)?;
    verify_candidate_media(&host, candidate)
}

fn configure_discarded_passes(context: &egui::Context) -> TestResult {
    let passes = std::num::NonZeroUsize::new(2).ok_or("invalid pass limit")?;
    context.options_mut(|options| options.max_passes = passes);
    context.on_begin_pass(
        "media discard regression",
        Arc::new(|ui| {
            if ui.ctx().current_pass_index() == 0 {
                ui.ctx().request_discard("media discard regression");
            }
        }),
    );
    Ok(())
}

fn observe_completed_passes(context: &egui::Context) -> Arc<AtomicUsize> {
    let completed = Arc::new(AtomicUsize::new(0));
    let observed = Arc::clone(&completed);
    context.on_end_pass(
        "media completed passes",
        Arc::new(move |_| {
            observed.fetch_add(1, Ordering::SeqCst);
        }),
    );
    completed
}

fn assert_candidate(candidate: &ObservedFrame<()>, completed: &AtomicUsize) -> TestResult {
    assert_eq!(completed.load(Ordering::SeqCst), 2);
    assert_eq!(candidate.pass.1, 1);
    assert_eq!(candidate.receipts.len(), 1);
    let receipt = candidate.receipts[0].clone();
    assert!(receipt.consumed_once());
    assert_eq!(
        candidate.closed.record().record_hash(),
        receipt.record_hash()
    );
    Ok(())
}

fn verify_candidate_media(host: &StorybookHost, candidate: ObservedFrame<()>) -> TestResult {
    let receipt = candidate.receipts[0].clone();
    let output = tempfile::tempdir()?;
    candidate.write_artifact(host, output.path(), "settled")?;
    crate::artifact_integrity::ArtifactIntegrity::verify(output.path(), "settled")?;
    let sidecar = read(output.path(), "settled.forwarding.json")?;
    let records = sidecar["pass_receipts"].as_array().ok_or("pass receipts")?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["record_hash"], receipt.record_hash());
    assert_eq!(
        records[0]["frame_serial"],
        receipt.forwarding_receipt().frame_serial()
    );
    assert_eq!(records[0]["consumed_once"], true);
    Ok(())
}
