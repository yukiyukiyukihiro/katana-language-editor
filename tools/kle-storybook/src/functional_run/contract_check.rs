use super::{FunctionalRunError, StorybookMode};
use crate::functional_cases::{FunctionalCase, IsolatedWorkspace};
use crate::host_types::StorybookHost;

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
    pub(crate) fn run_contract_preflight() -> Result<(), FunctionalRunError> {
        let mut failures = Vec::new();
        for &case in CASES {
            match run_case(case) {
                Ok(()) => eprintln!("KLE ContractCheck passed scenario: {case:?}"),
                Err(error) => {
                    eprintln!("KLE ContractCheck failed scenario {case:?}: {error}");
                    failures.push(format!("{case:?}: {error}"));
                }
            }
        }
        if failures.is_empty() {
            Ok(())
        } else {
            Err(FunctionalRunError::ScenarioFailures {
                mode: StorybookMode::ContractCheck,
                failures,
            })
        }
    }
}

fn run_case(case: FunctionalCase) -> Result<(), Box<dyn std::error::Error>> {
    let prefix = format!("kle-storybook-contract-{case:?}-");
    let workspace = IsolatedWorkspace::new(&prefix)?;
    let root = workspace.path();
    let mut host = match case {
        FunctionalCase::ReadOnlyReplacement => {
            StorybookHost::read_only_contract_workspace(&std::fs::canonicalize(root)?)?
        }
        _ => StorybookHost::functional_workspace(root)?,
    };
    host.run_functional_case(case, root)?;
    Ok(())
}
