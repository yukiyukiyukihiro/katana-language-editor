use super::{
    EMPTY_REPLACEMENT_MATCH_RANGE, ExpectedDocument as Doc, ExpectedSearch, FIRST_MATCH_RANGE,
    InputFailure, ORIGINAL, SECOND_MATCH_RANGE, StorybookHost,
};
use crate::functional_run::FunctionalRunState;
use katana_ui_core::egui::text_command_surface::KucInteractionActionClass;
use std::path::Path;

impl StorybookHost {
    pub(crate) fn input_query(&mut self, text: &'static str) -> Result<(), InputFailure> {
        self.input_click("kle.search:query", KucInteractionActionClass::TextInput)?;
        self.input_events(FunctionalRunState::select_all())?;
        self.input_events(vec![egui::Event::Text(text.into())])
    }

    pub(crate) fn check_search_navigation(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_search_x(root)?;
        self.input_search_control("kle.search:next")?;
        self.expect_search("next match", ExpectedSearch::x(Some(1)))?;
        self.expect_scroll_range(SECOND_MATCH_RANGE.0, SECOND_MATCH_RANGE.1)?;
        self.expect_document("next preserves document", root, Doc::INITIAL)?;
        self.input_search_control("kle.search:previous")?;
        self.expect_search("previous match", ExpectedSearch::x(Some(0)))?;
        self.expect_scroll_range(FIRST_MATCH_RANGE.0, FIRST_MATCH_RANGE.1)?;
        self.expect_document("previous preserves document", root, Doc::INITIAL)?;
        self.expect_case_disk(root, ORIGINAL)
    }

    pub(super) fn prepare_search_x(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_input_case(root)?;
        self.input_toolbar("search")?;
        self.input_query("x")?;
        self.expect_search("real query x", ExpectedSearch::x(Some(0)))?;
        self.expect_document("query preserves document", root, Doc::INITIAL)?;
        self.expect_case_disk(root, ORIGINAL)
    }

    pub(crate) fn check_empty_replacement(
        &mut self,
        root: &Path,
        all: bool,
    ) -> Result<(), InputFailure> {
        self.prepare_search_x(root)?;
        let action = if all {
            "kle.search:replace-all"
        } else {
            "kle.search:replace-one"
        };
        self.input_search_control(action)?;
        self.expect_document("empty replacement", root, Doc::empty(all, false))?;
        self.expect_empty_replacement_search(all)?;
        self.expect_case_disk(root, ORIGINAL)?;
        self.input_toolbar("undo")?;
        self.expect_document("undo replacement", root, Doc::UNDO_REPLACE)?;
        self.expect_search("undo restores matches", ExpectedSearch::x(Some(0)))?;
        self.input_toolbar("redo")?;
        self.expect_document("redo replacement", root, Doc::empty(all, true))?;
        self.expect_empty_replacement_search(all)?;
        self.expect_case_disk(root, ORIGINAL)
    }

    fn expect_empty_replacement_search(&self, all: bool) -> Result<(), InputFailure> {
        self.expect_search(
            "replacement refresh",
            ExpectedSearch {
                query: "x",
                replacement: "",
                regex: false,
                ranges: Some(if all {
                    &[]
                } else {
                    EMPTY_REPLACEMENT_MATCH_RANGE
                }),
                active: if all { None } else { Some(0) },
                invalid: false,
            },
        )
    }

    pub(crate) fn check_read_only_replacement(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.expect_document("initial read-only", root, Doc::INITIAL.read_only())?;
        self.probe_functional_frame().map_err(InputFailure::Run)?;
        self.input_toolbar("search")?;
        self.input_query("x")?;
        self.expect_search("read-only search", ExpectedSearch::x(Some(0)))?;
        match self.input_search_control("kle.search:replace-all") {
            Err(InputFailure::Locator(
                katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Disabled,
            )) => {}
            Err(error) => return Err(error),
            Ok(()) => {
                return Err(InputFailure::Observation(
                    "read-only replacement was enabled",
                ));
            }
        }
        self.expect_document(
            "read-only replacement rejected",
            root,
            Doc::INITIAL.read_only(),
        )?;
        self.expect_case_disk(root, ORIGINAL)
    }

    pub(crate) fn check_invalid_query(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.prepare_search_x(root)?;
        self.input_search_control("kle.search:use-regex")?;
        self.input_query("[")?;
        self.expect_search(
            "invalid regex",
            ExpectedSearch {
                query: "[",
                replacement: "",
                regex: true,
                ranges: None,
                active: None,
                invalid: true,
            },
        )?;
        let result = self.input_search_control("kle.search:replace-all");
        match result {
            Err(InputFailure::Locator(
                katana_ui_core::egui::text_command_surface::KucInteractionLocatorError::Disabled,
            )) => {}
            Err(error) => return Err(error),
            Ok(()) => {
                return Err(InputFailure::Observation(
                    "invalid-query replace was enabled",
                ));
            }
        }
        self.expect_document("invalid query preserves document", root, Doc::INITIAL)?;
        self.expect_case_disk(root, ORIGINAL)
    }
}
