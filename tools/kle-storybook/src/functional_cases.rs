use crate::functional_input::InputFailure;
use crate::host_types::StorybookHost;
use std::path::Path;

mod expected;
mod markdown;
mod media;
pub(crate) use media::PreparedMedia;
mod no_op;
mod replacement;
mod search;
pub(crate) use replacement::ReplacementFocus;
mod save;
#[cfg(test)]
mod tests;
#[cfg(feature = "native-acceptance")]
mod unicode;
use expected::{
    EMPTY_REPLACEMENT_MATCH_RANGE, ExpectedDocument, ExpectedSearch, FIRST_MATCH_RANGE,
    ORIGINAL_MATCH_RANGES, REGEX_DOUBLED_MATCH_RANGES, SECOND_MATCH_RANGE,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FunctionalCase {
    #[cfg(feature = "native-acceptance")]
    SyntheticUnicodeObservation,
    BoldHistory,
    SearchNavigation,
    ReplaceCurrentEmpty,
    ReplaceAllEmpty,
    SaveHistory,
    NonemptyAx,
    NonemptyTab,
    RegexAx,
    RegexTab,
    InvalidRegex,
    ReadOnlyReplacement,
    NoMatches,
    SameTextReplacement,
}

impl FunctionalCase {
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            #[cfg(feature = "native-acceptance")]
            "synthetic-unicode-observation" => Ok(Self::SyntheticUnicodeObservation),
            "bold-history" => Ok(Self::BoldHistory),
            "search-navigation" => Ok(Self::SearchNavigation),
            "replace-current-empty" => Ok(Self::ReplaceCurrentEmpty),
            "replace-all-empty" => Ok(Self::ReplaceAllEmpty),
            "save-history" => Ok(Self::SaveHistory),
            "nonempty-ax" => Ok(Self::NonemptyAx),
            "nonempty-tab" => Ok(Self::NonemptyTab),
            "regex-ax" => Ok(Self::RegexAx),
            "regex-tab" => Ok(Self::RegexTab),
            "invalid-regex" => Ok(Self::InvalidRegex),
            "read-only-replacement" => Ok(Self::ReadOnlyReplacement),
            "no-matches" => Ok(Self::NoMatches),
            "same-text-replacement" => Ok(Self::SameTextReplacement),
            _ => Err(format!("unknown functional editor case: {value}")),
        }
    }
}

pub(crate) const ORIGINAL: &str = "日x本x\n⭐️ / ☆\n";
pub(crate) const BOLD: &str = "**日x本x\n⭐️ / ☆\n**";
pub(crate) const SECONDARY: &str = "second document untouched\n";

pub(crate) struct IsolatedWorkspace {
    directory: tempfile::TempDir,
}

impl IsolatedWorkspace {
    pub(crate) fn new(prefix: &str) -> Result<Self, std::io::Error> {
        let directory = tempfile::Builder::new().prefix(prefix).tempdir()?;
        let workspace = Self { directory };
        std::fs::write(workspace.path().join("document.md"), ORIGINAL)?;
        std::fs::write(workspace.path().join("second.md"), SECONDARY)?;
        Ok(workspace)
    }

    pub(crate) fn path(&self) -> &Path {
        self.directory.path()
    }
}

impl StorybookHost {
    pub(crate) fn run_functional_case(
        &mut self,
        case: FunctionalCase,
        root: &Path,
    ) -> Result<(), InputFailure> {
        let root = std::fs::canonicalize(root)?;
        match case {
            #[cfg(feature = "native-acceptance")]
            FunctionalCase::SyntheticUnicodeObservation => self.check_unicode_observation(&root),
            FunctionalCase::BoldHistory => self.check_bold_history(&root),
            FunctionalCase::SearchNavigation => self.check_search_navigation(&root),
            FunctionalCase::ReplaceCurrentEmpty => self.check_empty_replacement(&root, false),
            FunctionalCase::ReplaceAllEmpty => self.check_empty_replacement(&root, true),
            FunctionalCase::SaveHistory => self.check_save_history(&root),
            case @ (FunctionalCase::NonemptyAx
            | FunctionalCase::NonemptyTab
            | FunctionalCase::RegexAx
            | FunctionalCase::RegexTab) => self.run_replacement_case(case, &root),
            FunctionalCase::InvalidRegex => self.check_invalid_query(&root),
            FunctionalCase::ReadOnlyReplacement => self.check_read_only_replacement(&root),
            FunctionalCase::NoMatches => self.check_no_matches(&root),
            FunctionalCase::SameTextReplacement => self.check_same_text_replacement(&root),
        }
    }

    fn run_replacement_case(
        &mut self,
        case: FunctionalCase,
        root: &Path,
    ) -> Result<(), InputFailure> {
        let (focus, regex) = match case {
            FunctionalCase::NonemptyAx => (ReplacementFocus::AccessKit, false),
            FunctionalCase::NonemptyTab => (ReplacementFocus::Tab, false),
            FunctionalCase::RegexAx => (ReplacementFocus::AccessKit, true),
            FunctionalCase::RegexTab => (ReplacementFocus::Tab, true),
            _ => return Err(InputFailure::Observation("not a replacement input case")),
        };
        self.check_nonempty_replacement(root, focus, regex)
    }

    pub(crate) fn expect_case_disk(&self, root: &Path, expected: &str) -> Result<(), InputFailure> {
        let actual = std::fs::read_to_string(root.join("document.md"))?;
        if actual != expected {
            return Err(InputFailure::Effect {
                case: "primary disk",
                expected: expected.into(),
                actual,
            });
        }
        let actual = std::fs::read_to_string(root.join("second.md"))?;
        if actual != SECONDARY {
            return Err(InputFailure::Effect {
                case: "secondary disk",
                expected: SECONDARY.into(),
                actual,
            });
        }
        Ok(())
    }

    pub(crate) fn prepare_input_case(&mut self, root: &Path) -> Result<(), InputFailure> {
        self.expect_document("initial", root, ExpectedDocument::INITIAL)?;
        self.expect_case_disk(root, ORIGINAL)?;
        self.probe_functional_frame().map_err(InputFailure::Run)
    }
}
