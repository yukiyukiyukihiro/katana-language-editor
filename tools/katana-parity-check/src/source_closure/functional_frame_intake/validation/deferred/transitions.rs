use super::super::super::model::{Forwarding, Host};
use super::super::Intake;

pub(super) fn check_clear_active<'a>(
    input: &'a Forwarding,
    applied: &'a Forwarding,
    settled: &Forwarding,
) -> Result<&'a str, String> {
    if input.host.before != input.host.after || input.host.after != applied.host.before {
        return Err("deferred tab input changed host state before apply".into());
    }
    Intake::validate_settled(applied, settled)?;
    if has_events(applied) {
        return Err("deferred tab apply frame contains new events".into());
    }
    let (Host::Text { path: before, .. }, Host::None { .. }) =
        (&applied.host.before, &applied.host.after)
    else {
        return Err("deferred tab collapse-to-none requires an active text document".into());
    };
    Ok(before)
}

pub(super) fn check_expansion<'a>(
    input: &'a Forwarding,
    applied: &'a Forwarding,
    settled: &Forwarding,
) -> Result<&'a str, String> {
    if input.host.before != input.host.after
        || input.host.after != applied.host.before
        || applied.host.before != applied.host.after
    {
        return Err("deferred tab expansion changed active host state".into());
    }
    Intake::validate_settled(applied, settled)?;
    if has_events(applied) {
        return Err("deferred tab expansion frame contains new events".into());
    }
    let Host::Text { path, .. } = &applied.host.after else {
        return Err("deferred tab expansion requires an active text document".into());
    };
    Ok(path)
}

pub(super) fn check_transition<'a>(
    input: &'a Forwarding,
    applied: &'a Forwarding,
    settled: &Forwarding,
) -> Result<(&'a str, &'a str), String> {
    if input.host.before != input.host.after || input.host.after != applied.host.before {
        return Err("deferred tab input changed host state before apply".into());
    }
    Intake::validate_settled(applied, settled)?;
    if has_events(applied) {
        return Err("deferred tab apply frame contains new events".into());
    }
    let (Host::Text { path: before, .. }, Host::Text { path: after, .. }) =
        (&applied.host.before, &applied.host.after)
    else {
        return Err("deferred tab collapse diagnostic requires two active text documents".into());
    };
    if before == after {
        return Err("deferred tab collapse diagnostic requires an active document switch".into());
    }
    Ok((before, after))
}

pub(super) fn check_preserve_outside_active<'a>(
    input: &'a Forwarding,
    applied: &'a Forwarding,
    settled: &Forwarding,
) -> Result<&'a str, String> {
    if input.host.before != input.host.after
        || input.host.after != applied.host.before
        || applied.host.before != applied.host.after
    {
        return Err("deferred tab preserve-active diagnostic changed active host state".into());
    }
    Intake::validate_settled(applied, settled)?;
    if has_events(applied) {
        return Err("deferred tab preserve-active frame contains new events".into());
    }
    let Host::Text {
        path,
        binding_epoch,
        ..
    } = &applied.host.after
    else {
        return Err(
            "deferred tab preserve-active diagnostic requires an active text document".into(),
        );
    };
    let matches_binding = |host: &Host| matches!(host, Host::Text { path: settled_path, binding_epoch: settled_epoch, .. } if settled_path == path && settled_epoch == binding_epoch);
    if !matches_binding(&settled.host.before) || !matches_binding(&settled.host.after) {
        return Err("deferred tab preserve-active diagnostic changed active binding".into());
    }
    Ok(path)
}

fn has_events(frame: &Forwarding) -> bool {
    frame
        .pass_receipts
        .iter()
        .any(|receipt| receipt.event_cardinality != 0)
}
