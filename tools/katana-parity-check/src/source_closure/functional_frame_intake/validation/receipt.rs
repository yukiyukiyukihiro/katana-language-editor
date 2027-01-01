use super::super::model::{Forwarding, Receipt};
use super::Intake;

impl Intake<'_> {
    pub(super) fn validate_receipt(
        &mut self,
        receipt: &Receipt,
        last: bool,
        forwarding: &Forwarding,
    ) -> Result<(), String> {
        if receipt.root_identity.trim().is_empty() || !receipt.consumed_once {
            return Err("invalid root identity or unconsumed receipt".into());
        }
        self.validate_root(&receipt.root_identity)?;
        self.validate_sequence(receipt)?;
        Self::validate_fingerprints(receipt)?;
        if last
            && (receipt.record_hash != forwarding.root_record_hash
                || receipt.accessibility_snapshot_hash != forwarding.accessibility_snapshot_hash)
        {
            return Err("last receipt differs from forwarding hashes".into());
        }
        Ok(())
    }

    fn validate_root(&mut self, identity: &str) -> Result<(), String> {
        if self
            .root_identity
            .as_ref()
            .is_some_and(|previous| previous != identity)
        {
            return Err("functional frames crossed root identity".into());
        }
        self.root_identity
            .get_or_insert_with(|| identity.to_owned());
        Ok(())
    }

    fn validate_sequence(&mut self, receipt: &Receipt) -> Result<(), String> {
        if receipt.frame_serial == 0
            || self
                .frame_serial
                .is_some_and(|value| receipt.frame_serial <= value)
            || self
                .presentation_revision
                .is_some_and(|value| receipt.presentation_revision <= value)
        {
            return Err("functional receipt sequence is not increasing".into());
        }
        if self
            .state_revision
            .is_some_and(|previous| receipt.state_revision < previous)
        {
            return Err("functional state revision decreased within one root".into());
        }
        self.frame_serial = Some(receipt.frame_serial);
        self.presentation_revision = Some(receipt.presentation_revision);
        self.state_revision = Some(receipt.state_revision);
        Ok(())
    }

    fn validate_fingerprints(receipt: &Receipt) -> Result<(), String> {
        for value in [
            &receipt.record_hash,
            &receipt.paint_plan_hash,
            &receipt.accessibility_snapshot_hash,
        ] {
            Intake::hash(value)?;
        }
        if receipt.correlation_fingerprint.is_empty() || receipt.event_batch_fingerprint.is_empty()
        {
            return Err("empty opaque functional receipt fingerprint".into());
        }
        Ok(())
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Stamp {
    pub(super) frame_number: u64,
    frame_serial: u64,
}

impl Stamp {
    pub(super) fn matches(&self, frame: &super::super::model::Forwarding) -> bool {
        frame
            .pass_receipts
            .last()
            .is_some_and(|receipt| receipt.frame_serial == self.frame_serial)
    }
}
