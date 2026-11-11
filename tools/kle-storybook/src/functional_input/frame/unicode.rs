use super::{InputFailure, ObservedFrame};
use crate::host_types::StorybookHost;
use katana_ui_core::native_ime_evidence::{
    NativeFrameObservations, NativeObservationHashes, RgbaCropObservation,
};

#[cfg(test)]
mod tests;

impl<T> ObservedFrame<T> {
    pub(crate) fn unicode_observations(
        &self,
        host: &StorybookHost,
        star_range: (usize, usize),
        control_range: (usize, usize),
        committed_range: (usize, usize),
    ) -> Result<
        (
            NativeFrameObservations,
            RgbaCropObservation,
            NativeObservationHashes,
        ),
        InputFailure,
    > {
        self.validate_binding(host)?;
        let receipt = self.receipts.last().ok_or(InputFailure::MissingRoot)?;
        let star = self
            .closed
            .observe_unicode(star_range)
            .map_err(InputFailure::Unicode)?;
        let control = self
            .closed
            .observe_unicode(control_range)
            .map_err(InputFailure::Unicode)?;
        star.native_observations(&control, receipt.forwarding_receipt(), committed_range)
            .map_err(InputFailure::Unicode)
    }
}
