use super::{Port, TestResult};
use katana_ui_core::egui::text_command_surface::{
    TabStripCorrelation, TabStripProposal, TabStripProposalOperation as Operation,
    TabStripProposalOrigin, TabStripProposalPortError, TabStripTabPlacement, TabStripTabTarget,
};

impl Port {
    pub fn second(&self) -> TabStripTabTarget {
        self.second.clone()
    }

    pub fn target(&self) -> TabStripTabTarget {
        self.target.clone()
    }

    pub fn start_result(&mut self, nonce: u64) -> Result<(), TabStripProposalPortError> {
        self.start_with_origin_result(nonce, Some(TabStripProposalOrigin::TabBody))
    }

    pub fn start_with_origin_result(
        &mut self,
        nonce: u64,
        origin: Option<TabStripProposalOrigin>,
    ) -> Result<(), TabStripProposalPortError> {
        let mut proposal = TabStripProposal::new(
            nonce,
            self.correlation.clone(),
            Operation::StartDrag(self.target.clone()),
        );
        if let Some(origin) = origin {
            proposal = proposal.with_origin(origin);
        }
        self.handle.forward_once(proposal)
    }

    pub fn select_next_result(&mut self, nonce: u64) -> Result<(), TabStripProposalPortError> {
        self.handle.forward_once(
            TabStripProposal::new(nonce, self.correlation.clone(), Operation::SelectNext)
                .with_origin(TabStripProposalOrigin::Navigation),
        )
    }

    pub fn select_next_wrong_correlation(
        &mut self,
        nonce: u64,
    ) -> Result<(), TabStripProposalPortError> {
        self.handle.forward_once(
            TabStripProposal::new(
                nonce,
                TabStripCorrelation::from_opaque_bytes(vec![9]),
                Operation::SelectNext,
            )
            .with_origin(TabStripProposalOrigin::Navigation),
        )
    }

    pub fn start(&mut self, nonce: u64) -> TestResult {
        self.start_result(nonce)
            .map_err(|error| format!("start: {error:?}").into())
    }

    pub fn start_wrong_correlation(&mut self, nonce: u64) -> Result<(), TabStripProposalPortError> {
        self.handle.forward_once(
            TabStripProposal::new(
                nonce,
                TabStripCorrelation::from_opaque_bytes(vec![9]),
                Operation::StartDrag(self.target.clone()),
            )
            .with_origin(TabStripProposalOrigin::TabBody),
        )
    }

    pub fn finish_result(
        &mut self,
        nonce: u64,
        destination: Option<TabStripTabPlacement>,
    ) -> Result<(), TabStripProposalPortError> {
        self.handle.forward_once(
            TabStripProposal::new(
                nonce,
                self.correlation.clone(),
                Operation::FinishDrag {
                    committed: true,
                    destination,
                },
            )
            .with_origin(TabStripProposalOrigin::DragTerminal),
        )
    }

    pub fn finish(&mut self, nonce: u64, destination: Option<TabStripTabPlacement>) -> TestResult {
        self.finish_result(nonce, destination)
            .map_err(|error| format!("finish: {error:?}").into())
    }

    pub fn finish_uncommitted(&mut self, nonce: u64) -> Result<(), TabStripProposalPortError> {
        self.handle.forward_once(
            TabStripProposal::new(
                nonce,
                self.correlation.clone(),
                Operation::FinishDrag {
                    committed: false,
                    destination: Some(TabStripTabPlacement::EndOfStrip),
                },
            )
            .with_origin(TabStripProposalOrigin::DragTerminal),
        )
    }

    pub fn finish_wrong_correlation(
        &mut self,
        nonce: u64,
    ) -> Result<(), TabStripProposalPortError> {
        self.handle.forward_once(
            TabStripProposal::new(
                nonce,
                TabStripCorrelation::from_opaque_bytes(vec![9]),
                Operation::FinishDrag {
                    committed: true,
                    destination: Some(TabStripTabPlacement::EndOfStrip),
                },
            )
            .with_origin(TabStripProposalOrigin::DragTerminal),
        )
    }

    pub fn cancel(&mut self, nonce: u64) -> TestResult {
        self.handle
            .forward_once(
                TabStripProposal::new(nonce, self.correlation.clone(), Operation::CancelDrag)
                    .with_origin(TabStripProposalOrigin::DragTerminal),
            )
            .map_err(|error| format!("cancel: {error:?}").into())
    }
}
