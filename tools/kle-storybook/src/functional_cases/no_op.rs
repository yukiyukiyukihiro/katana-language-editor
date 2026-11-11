use super::{ExpectedDocument as Doc, ExpectedSearch, InputFailure, ORIGINAL, StorybookHost};
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::text_command_surface::KucInteractionLocatorError;
use std::path::Path;

impl StorybookHost {
    pub(crate) fn check_no_matches(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_search_x(root)?;
        self.input_query("missing")?;
        self.expect_search(
            "no matches",
            ExpectedSearch {
                query: "missing",
                replacement: "",
                regex: false,
                ranges: Some(&[]),
                active: None,
                invalid: false,
            },
        )?;
        match self.input_search_control("kle.search:replace-all") {
            Err(InputFailure::Locator(KucInteractionLocatorError::Disabled)) => {}
            Err(error) => return Err(error),
            Ok(()) => {
                return Err(InputFailure::Observation(
                    "no-match replacement was enabled",
                ));
            }
        }
        self.expect_document("no matches preserve document", root, Doc::INITIAL)?;
        self.expect_case_disk(root, ORIGINAL)
    }

    pub(crate) fn check_same_text_replacement(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_search_x(root)?;
        self.input_focus_accesskit("Replace with")?;
        self.input_events(FunctionalRunState::select_all())?;
        self.input_events(vec![egui::Event::Text("x".into())])?;
        self.expect_search(
            "same-text input",
            ExpectedSearch {
                replacement: "x",
                ..ExpectedSearch::x(Some(0))
            },
        )?;
        self.input_search_control("kle.search:replace-all")?;
        self.expect_document("same text is no edit", root, Doc::INITIAL)?;
        self.expect_search(
            "same-text matches retained",
            ExpectedSearch {
                replacement: "x",
                ..ExpectedSearch::x(Some(0))
            },
        )?;
        self.expect_case_disk(root, ORIGINAL)
    }
}
