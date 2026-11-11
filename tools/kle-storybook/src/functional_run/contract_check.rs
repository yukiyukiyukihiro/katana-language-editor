use super::{FunctionalRunError, StorybookMode};
use crate::functional_cases::{FunctionalCase, ORIGINAL, SECONDARY};
use crate::host_types::StorybookHost;
use std::path::Path;

#[path = "contract_check/read_only.rs"]
mod read_only;

const CASES: &[FunctionalCase] = &[
    #[cfg(feature = "native-acceptance")]
    FunctionalCase::SyntheticUnicodeObservation,
    FunctionalCase::BoldHistory,
    FunctionalCase::SearchNavigation,
    FunctionalCase::ReplaceCurrentEmpty,
    FunctionalCase::ReplaceAllEmpty,
    FunctionalCase::SaveHistory,
    FunctionalCase::NonemptyAx,
    FunctionalCase::NonemptyTab,
    FunctionalCase::RegexAx,
    FunctionalCase::RegexTab,
    FunctionalCase::InvalidRegex,
    FunctionalCase::ReadOnlyReplacement,
    FunctionalCase::NoMatches,
    FunctionalCase::SameTextReplacement,
];

impl StorybookHost {
    pub(super) fn run_contract_check(&mut self) -> Result<(), FunctionalRunError> {
        let mut failures = Vec::new();
        for &case in CASES {
            let workspace = match IsolatedWorkspace::new(case) {
                Ok(workspace) => workspace,
                Err(error) => {
                    eprintln!(
                        "KLE ContractCheck failed scenario {case:?}: workspace setup failed: {error}"
                    );
                    failures.push(format!("{case:?}: workspace setup failed: {error}"));
                    continue;
                }
            };
            match run_case(case, workspace.path()) {
                Ok(()) => eprintln!("KLE ContractCheck passed scenario: {case:?}"),
                Err(error) => {
                    eprintln!("KLE ContractCheck failed scenario {case:?}: {error}");
                    failures.push(format!("{case:?}: {error}"));
                }
            }
        }
        if failures.is_empty() {
            Err(FunctionalRunError::Incomplete(StorybookMode::ContractCheck))
        } else {
            Err(FunctionalRunError::ScenarioFailures {
                mode: StorybookMode::ContractCheck,
                failures,
            })
        }
    }
}

fn run_case(case: FunctionalCase, root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let mut host = match case {
        FunctionalCase::ReadOnlyReplacement => {
            StorybookHost::read_only_contract_workspace(&std::fs::canonicalize(root)?)?
        }
        _ => StorybookHost::functional_workspace(root)?,
    };
    host.run_functional_case(case, root)?;
    Ok(())
}

struct IsolatedWorkspace {
    directory: tempfile::TempDir,
}

impl IsolatedWorkspace {
    fn new(case: FunctionalCase) -> Result<Self, std::io::Error> {
        let directory = tempfile::Builder::new()
            .prefix(&format!("kle-storybook-contract-{case:?}-"))
            .tempdir()?;
        let workspace = Self { directory };
        std::fs::write(workspace.path().join("document.md"), ORIGINAL)?;
        std::fs::write(workspace.path().join("second.md"), SECONDARY)?;
        Ok(workspace)
    }

    fn path(&self) -> &Path {
        self.directory.path()
    }
}
