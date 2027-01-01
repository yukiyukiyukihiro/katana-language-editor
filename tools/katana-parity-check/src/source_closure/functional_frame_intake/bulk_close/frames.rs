use super::super::super::consumer_artifact_intake::files::read_json;
use super::super::{
    model::{Forwarding, Host, Manifest},
    validation::Intake,
};
use super::{STAGES, records::Checked};
use std::path::Path;

pub(super) fn validate(root: &Path, checked: &Checked) -> Result<(), String> {
    let baseline: Manifest = read_json(root, "input.manifest.json", "KUC manifest")?;
    let size = (baseline.width, baseline.height);
    let mut intake = Intake::new(root);
    let input = intake.read_frame(STAGES[0], size)?;
    let applied = intake.read_frame(STAGES[1], size)?;
    let settled = intake.read_frame(STAGES[2], size)?;
    check_chain([&input, &applied, &settled], checked)
}

fn check_chain(
    frames @ [input, applied, settled]: [&Forwarding; STAGES.len()],
    checked: &Checked,
) -> Result<(), String> {
    check_receipts(frames, checked)?;
    if input.host.before != input.host.after
        || input.host.after != applied.host.before
        || applied.host.after != settled.host.before
        || settled.host.before != settled.host.after
        || input.pixel_hash == applied.pixel_hash
    {
        return Err("bulk-close host continuity or changed-frame proof differs".into());
    }
    check_active(
        &input.host.before,
        Some(&checked.before_active),
        Some(checked.before_index),
    )?;
    check_active(
        &settled.host.after,
        checked.after_active.as_deref(),
        checked.after_index,
    )?;
    check_effect(
        &input.host.before,
        &settled.host.after,
        checked.binding_epoch,
    )
}

fn check_receipts(frames: [&Forwarding; STAGES.len()], checked: &Checked) -> Result<(), String> {
    for (frame, stamp) in frames.into_iter().zip(&checked.frames) {
        let [receipt] = frame.pass_receipts.as_slice() else {
            return Err("expected one closed bulk-close forwarding pass per frame".into());
        };
        if receipt.frame_serial != stamp.frame_serial {
            return Err("bulk-close forwarding frame serial differs from effect record".into());
        }
    }
    Ok(())
}

fn check_active(
    host: &Host,
    expected_path: Option<&str>,
    expected_index: Option<usize>,
) -> Result<(), String> {
    let (path, index) = match host {
        Host::Text {
            path, active_index, ..
        } => (Some(path.as_str()), Some(*active_index)),
        Host::None { .. } => (None, None),
        _ => return Err("unexpected host kind in bulk-close observed frame".into()),
    };
    if (path, index) != (expected_path, expected_index) {
        return Err("bulk-close observed active document differs from saved snapshot".into());
    }
    Ok(())
}

fn check_effect(before: &Host, after: &Host, epoch: u64) -> Result<(), String> {
    if let Host::None { binding_epoch } = after {
        return if *binding_epoch == epoch {
            Ok(())
        } else {
            Err("bulk-close applied host epoch differs from effect record".into())
        };
    }
    let Host::Text {
        active_index,
        binding_epoch,
        ..
    } = after
    else {
        return Err("unexpected bulk-close effect host".into());
    };
    let mut retained = before.clone();
    if let Host::Text {
        active_index: expected_index,
        ..
    } = &mut retained
    {
        *expected_index = *active_index;
    }
    if *binding_epoch != epoch || retained != *after {
        return Err(
            "bulk-close active buffer or applied epoch differs from observed effect".into(),
        );
    }
    Ok(())
}
