use super::save_assertions::{assert_saved, assert_storage_rejection, latest_rejection};
use super::{AppCase, BOLD_DOCUMENT, FOREIGN, INITIAL, TestResult};
use kle_storybook_host::{DocumentState, HostError};

pub(super) struct RejectedSave {
    pub(super) case: AppCase,
    pub(super) notice: String,
    edited: DocumentState,
    rejected: *const HostError,
}

impl RejectedSave {
    pub(super) fn new() -> TestResult<Self> {
        let mut case = AppCase::new()?;
        case.bold_for_save()?;
        let edited = case.active_state()?;
        assert!(edited.dirty);
        assert_eq!(edited.text, BOLD_DOCUMENT);
        assert_eq!(std::fs::read_to_string(case.document())?, INITIAL);
        std::fs::write(case.document(), FOREIGN)?;
        case.save_from_context_menu()?;
        let notice = assert_storage_rejection(&case, &edited)?;
        let rejected = latest_rejection(&case)?;
        Ok(Self {
            case,
            notice,
            edited,
            rejected,
        })
    }

    pub(super) fn recover(&mut self) -> TestResult {
        std::fs::write(self.case.document(), INITIAL)?;
        self.case.save_from_context_menu()?;
        self.assert_saved()
    }

    pub(super) fn assert_saved(&self) -> TestResult {
        assert_saved(&self.case, &self.edited, self.rejected)
    }
}
