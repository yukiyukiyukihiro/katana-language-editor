#[cfg(feature = "native-acceptance")]
use super::NativeEvidenceCapture;
use super::{NativeCoordinator, WindowLifecycleFailure};
use crate::root_runtime::FinishedRoot;

impl NativeCoordinator {
    #[cfg(feature = "native-acceptance")]
    pub(in crate::window) fn with_observation(
        mut self,
        workspace: &std::path::Path,
        frame_limit: Option<usize>,
    ) -> std::io::Result<Self> {
        self.evidence = NativeEvidenceCapture::from_environment(workspace, frame_limit)?;
        Ok(self)
    }

    #[cfg(feature = "native-acceptance")]
    pub(in crate::window) fn observe_raw_input(&mut self, input: &egui::RawInput) {
        if let Some(evidence) = &mut self.evidence {
            evidence.observe_raw_input(input);
        }
    }

    #[cfg(feature = "native-acceptance")]
    pub(in crate::window) fn require_native_evidence(&self) -> Result<(), WindowLifecycleFailure> {
        if let Some(evidence) = &self.evidence {
            evidence
                .require_finished()
                .map_err(WindowLifecycleFailure::NativeEvidence)?;
        }
        Ok(())
    }

    pub(super) fn finish_evidence(
        &mut self,
        _context: &egui::Context,
        _frame: u64,
        _root: &FinishedRoot,
    ) -> Result<(), WindowLifecycleFailure> {
        #[cfg(feature = "native-acceptance")]
        if let Some(evidence) = &mut self.evidence
            && evidence
                .finish_frame(_frame, _root)
                .map_err(WindowLifecycleFailure::NativeEvidence)?
        {
            _context.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        Ok(())
    }
}
