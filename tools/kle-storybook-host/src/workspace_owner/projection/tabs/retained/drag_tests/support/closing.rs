use super::{Port, TestResult};
use katana_ui_core::egui::text_command_surface::{
    TabStripProposal, TabStripProposalOperation as Operation, TabStripProposalOrigin,
};

impl Port {
    pub fn close(&mut self, nonce: u64) -> TestResult {
        self.handle
            .forward_once(
                TabStripProposal::new(
                    nonce,
                    self.correlation.clone(),
                    Operation::RequestClose(self.target.clone()),
                )
                .with_origin(TabStripProposalOrigin::TrailingControl),
            )
            .map_err(|error| format!("close: {error:?}").into())
    }
}
