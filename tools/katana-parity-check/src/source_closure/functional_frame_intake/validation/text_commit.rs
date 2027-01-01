use super::{Intake, StageIndex};
use crate::source_closure::functional_frame_intake::model::{Forwarding, Host};
use std::path::Path;

const STAGES: &[&str] = &["original", "selected", "preedit", "commit", "resize"];
const ORIGINAL: &str = "日x本x\n⭐️ / ☆\n";
const TYPED: &str = "入力";
const COMMIT_EVENTS: usize = 4;

pub(in crate::source_closure::functional_frame_intake) fn validate(
    root: &Path,
    index: StageIndex,
) -> Result<(), String> {
    if !index
        .stage_pairs
        .iter()
        .map(|pair| pair.semantic_stage.as_str())
        .eq(STAGES.iter().copied())
    {
        return Err("text commit requires the complete ordered functional motion case".into());
    }
    let commit = index
        .stage_pairs
        .iter()
        .find(|pair| pair.semantic_stage == "commit")
        .ok_or("functional text commit stage missing")?;
    let dimensions = commit.dimensions;
    let stage = commit.input_stage.clone();
    Intake::new(root).validate(index)?;
    let frame = Intake::new(root).read_frame(&stage, dimensions)?;
    verify_mutation(&frame)
}

fn verify_mutation(frame: &Forwarding) -> Result<(), String> {
    let before = &frame.host.before;
    let after = &frame.host.after;
    let delivered = frame
        .pass_receipts
        .iter()
        .filter(|receipt| receipt.event_cardinality != 0)
        .map(|receipt| receipt.event_cardinality);
    if !original(before)
        || !typed(after)
        || !same_host(before, after)
        || !delivered.eq([COMMIT_EVENTS])
    {
        return Err(
            "functional text commit does not show the reviewed once-only buffer mutation".into(),
        );
    }
    Ok(())
}

fn original(host: &Host) -> bool {
    matches!(host, Host::Text {
        text, selection_anchor: 0, selection_focus, document_revision: 1,
        read_only: false, dirty: false, undo_len: 0, redo_len: 0, active_index: 0, ..
    } if text == ORIGINAL && *selection_focus == ORIGINAL.len())
}

fn typed(host: &Host) -> bool {
    matches!(host, Host::Text {
        text, selection_anchor, selection_focus, document_revision: 2,
        read_only: false, dirty: true, undo_len: 1, redo_len: 0, active_index: 0, ..
    } if text == TYPED && *selection_anchor == TYPED.len() && selection_focus == selection_anchor)
}

fn same_host(before: &Host, after: &Host) -> bool {
    let (
        Host::Text {
            path,
            binding_epoch,
            search,
            ..
        },
        Host::Text {
            path: current,
            binding_epoch: epoch,
            search: current_search,
            ..
        },
    ) = (before, after)
    else {
        return false;
    };
    path == current
        && binding_epoch == epoch
        && search == current_search
        && search.as_ref().is_some_and(|search| !search.visible)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source_closure::functional_frame_intake::model::{HostPair, Receipt};

    fn document(edited: bool) -> Host {
        let text = if edited { TYPED } else { ORIGINAL };
        Host::Text {
            path: "workspace/document.md".into(),
            text: text.into(),
            selection_anchor: if edited { text.len() } else { 0 },
            selection_focus: text.len(),
            document_revision: if edited { 2 } else { 1 },
            read_only: false,
            dirty: edited,
            undo_len: usize::from(edited),
            redo_len: 0,
            search: Some(Box::new(
                crate::source_closure::functional_frame_intake::model::Search {
                    visible: false,
                    query: String::new(),
                    replacement: String::new(),
                    regex: false,
                    case_sensitive: false,
                    whole_word: false,
                    matches: Some(Vec::new()),
                    active_index: None,
                    validation_error: None,
                    pending_scroll: None,
                },
            )),
            binding_epoch: 0,
            active_index: 0,
        }
    }

    fn receipt(cardinality: usize) -> Receipt {
        Receipt {
            root_identity: String::new(),
            frame_serial: 0,
            presentation_revision: 0,
            state_revision: 0,
            record_hash: String::new(),
            paint_plan_hash: String::new(),
            accessibility_snapshot_hash: String::new(),
            correlation_fingerprint: String::new(),
            event_batch_fingerprint: String::new(),
            event_cardinality: cardinality,
            consumed_once: true,
        }
    }

    #[test]
    fn rejects_the_wrong_document_or_duplicate_input_delivery() -> Result<(), String> {
        let mut frame = Forwarding {
            schema: String::new(),
            stage_id: String::new(),
            png_sha256: String::new(),
            pixel_hash: String::new(),
            root_record_hash: String::new(),
            accessibility_snapshot_hash: String::new(),
            pass_receipts: vec![receipt(COMMIT_EVENTS)],
            host: HostPair {
                before: document(false),
                after: document(true),
            },
        };
        verify_mutation(&frame)?;
        frame.pass_receipts.push(receipt(COMMIT_EVENTS));
        assert!(verify_mutation(&frame).is_err());
        frame.pass_receipts.pop();
        if let Host::Text { path, .. } = &mut frame.host.after {
            *path = "workspace/other.md".into();
        }
        assert!(verify_mutation(&frame).is_err());
        Ok(())
    }
}
