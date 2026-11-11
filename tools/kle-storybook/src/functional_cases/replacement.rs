use super::{
    ExpectedDocument as Doc, ExpectedSearch, InputFailure, ORIGINAL, ORIGINAL_MATCH_RANGES,
    REGEX_DOUBLED_MATCH_RANGES, StorybookHost,
};
use crate::functional_run::FunctionalRunState;
use std::path::Path;

#[derive(Debug, Clone, Copy)]
pub(crate) enum ReplacementFocus {
    AccessKit,
    Tab,
}

impl StorybookHost {
    pub(crate) fn check_nonempty_replacement(
        &mut self,
        root: &Path,
        focus: ReplacementFocus,
        regex: bool,
    ) -> Result<(), InputFailure> {
        self.prepare_replacement_value(root, focus, regex)?;
        self.input_search_control("kle.search:replace-all")?;
        self.expect_document("nonempty replacement", root, Doc::nonempty(regex, false))?;
        self.expect_nonempty_search(regex, true)?;
        self.expect_case_disk(root, ORIGINAL)?;
        self.input_toolbar("undo")?;
        self.expect_document("undo nonempty replacement", root, Doc::UNDO_REPLACE)?;
        self.expect_nonempty_search(regex, false)?;
        self.expect_case_disk(root, ORIGINAL)?;
        self.input_toolbar("redo")?;
        self.expect_document(
            "redo nonempty replacement",
            root,
            Doc::nonempty(regex, true),
        )?;
        self.expect_nonempty_search(regex, true)?;
        self.expect_case_disk(root, ORIGINAL)
    }

    fn expect_nonempty_search(&self, regex: bool, replaced: bool) -> Result<(), InputFailure> {
        let ranges: &'static [(usize, usize)] = match (regex, replaced) {
            (false, true) => &[],
            (true, true) => REGEX_DOUBLED_MATCH_RANGES,
            (_, false) => ORIGINAL_MATCH_RANGES,
        };
        self.expect_search(
            "nonempty replacement search",
            ExpectedSearch {
                query: if regex { "(x)" } else { "x" },
                replacement: if regex { "$1$1" } else { "Q" },
                regex,
                ranges: Some(ranges),
                active: if ranges.is_empty() { None } else { Some(0) },
                invalid: false,
            },
        )
    }

    fn prepare_replacement_value(
        &mut self,
        root: &Path,
        focus: ReplacementFocus,
        regex: bool,
    ) -> Result<(), InputFailure> {
        self.prepare_search_x(root)?;
        let (query, replacement) = self.configure_replacement_query(regex)?;
        self.input_replacement_value(focus, replacement)?;
        self.expect_search(
            "real nonempty replacement input",
            ExpectedSearch {
                query,
                replacement,
                regex,
                ranges: Some(ORIGINAL_MATCH_RANGES),
                active: Some(0),
                invalid: false,
            },
        )?;
        self.expect_document("replacement field preserves document", root, Doc::INITIAL)
    }

    fn configure_replacement_query(
        &mut self,
        regex: bool,
    ) -> Result<(&'static str, &'static str), InputFailure> {
        if !regex {
            return Ok(("x", "Q"));
        }
        self.input_search_control("kle.search:use-regex")?;
        self.input_query("(x)")?;
        Ok(("(x)", "$1$1"))
    }

    fn input_replacement_value(
        &mut self,
        focus: ReplacementFocus,
        value: &'static str,
    ) -> Result<(), InputFailure> {
        match focus {
            ReplacementFocus::AccessKit => self.input_focus_accesskit("Replace with")?,
            ReplacementFocus::Tab => self.input_replacement_tab()?,
        }
        self.input_events(FunctionalRunState::select_all())?;
        self.input_events(vec![egui::Event::Text(value.into())])
    }
}
