use super::super::super::model::{Forwarding, Host};
use crate::source_closure::consumer_artifact_intake::files::read_json;
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Stamp {
    frame_number: u64,
    frame_serial: u64,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Effect {
    schema: String,
    workspace_group_key: String,
    queued: Stamp,
    applied: Stamp,
    settled: Stamp,
    binding_epoch: u64,
    successful_session_writes: u64,
    workspace_before_sha256: String,
    workspace_after_sha256: String,
}

impl Stamp {
    fn matches(&self, frame: &Forwarding) -> bool {
        frame
            .pass_receipts
            .last()
            .is_some_and(|receipt| receipt.frame_serial == self.frame_serial)
    }
}

pub(super) fn validate(
    root: &Path,
    key: &str,
    frames: (&Forwarding, &Forwarding, &Forwarding),
    allow_none: bool,
    workspace_hashes: (&str, &str),
) -> Result<(), String> {
    let effect: Effect = read_json(root, "workspace-effect.json", "workspace effect diagnostic")?;
    effect.validate(key, frames, allow_none, workspace_hashes)
}

impl Effect {
    fn validate(
        &self,
        key: &str,
        (input, applied, settled): (&Forwarding, &Forwarding, &Forwarding),
        allow_none: bool,
        (before_hash, after_hash): (&str, &str),
    ) -> Result<(), String> {
        if self.schema != "kle.deferred-tab-effect-diagnostic.v2"
            || self.workspace_group_key != key
            || self.successful_session_writes != 1
            || self.workspace_before_sha256 != before_hash
            || self.workspace_after_sha256 != after_hash
        {
            return Err("deferred tab effect diagnostic does not match workspace operation".into());
        }
        if self.queued.frame_number == 0
            || self.queued.frame_number.checked_add(1) != Some(self.applied.frame_number)
            || self.applied.frame_number.checked_add(1) != Some(self.settled.frame_number)
            || !self.queued.matches(input)
            || !self.applied.matches(applied)
            || !self.settled.matches(settled)
            || !matches!(&applied.host.after, Host::Text { binding_epoch, .. } if *binding_epoch == self.binding_epoch)
                && !(allow_none
                    && matches!(&applied.host.after, Host::None { binding_epoch } if *binding_epoch == self.binding_epoch))
        {
            return Err("deferred tab effect diagnostic does not match frame sequence".into());
        }
        Ok(())
    }
}
