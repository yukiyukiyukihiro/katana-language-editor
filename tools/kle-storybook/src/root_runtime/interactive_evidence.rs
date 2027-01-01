use super::root_dispatch_evidence::StorybookDispatchEvidence;
use super::{AppDomainError, StorybookEvidenceError, StorybookGenericRootForwarder};
use katana_language_editor_egui::KucRootBindingReceipt;

pub(super) fn dispatch_evidence(
    forwarder: StorybookGenericRootForwarder,
) -> Result<StorybookDispatchEvidence, AppDomainError> {
    forwarder
        .into_evidence()
        .map_err(|error| AppDomainError::Evidence(StorybookEvidenceError::Dispatch(error)))
}

pub(super) fn validate_interactive_evidence(
    receipt: &KucRootBindingReceipt,
    evidence: &StorybookDispatchEvidence,
) -> Result<(), AppDomainError> {
    validate_interactive_dispatch(receipt, evidence)?;
    if !receipt.consumed_once() {
        return Err(AppDomainError::Evidence(
            StorybookEvidenceError::NotConsumed,
        ));
    }
    Ok(())
}

fn validate_interactive_dispatch(
    receipt: &KucRootBindingReceipt,
    evidence: &StorybookDispatchEvidence,
) -> Result<(), AppDomainError> {
    let dispatched_by_root = evidence
        .dispatch_receipt()
        .class_dispatches()
        .iter()
        .map(|record| (record.child_class, record.event_count))
        .collect::<Vec<_>>();
    if dispatched_by_root != evidence.class_dispatch_records() {
        return Err(AppDomainError::Evidence(
            StorybookEvidenceError::DispatchMismatch,
        ));
    }
    let forwarded = evidence
        .class_dispatch_records()
        .iter()
        .map(|(_, count)| count)
        .sum::<usize>();
    if forwarded > receipt.event_cardinality() {
        return Err(AppDomainError::Evidence(
            StorybookEvidenceError::CardinalityExceeded,
        ));
    }
    Ok(())
}
