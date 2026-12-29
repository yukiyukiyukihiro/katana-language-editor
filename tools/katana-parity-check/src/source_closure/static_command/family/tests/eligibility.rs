use super::super::super::pins;
use super::super::{eligibility::Eligibility, specs::FileCommandKey};
use super::support::{collect, fixed};

#[derive(Clone, Copy)]
struct EligibilityInput {
    workspace: bool,
    active: bool,
    recently_closed: bool,
}

impl Eligibility {
    fn accepts(self, input: EligibilityInput) -> bool {
        match self {
            Self::Always => true,
            Self::WorkspacePresent => input.workspace,
            Self::ActiveDocumentPresent => input.active,
            Self::RecentlyClosedNonempty => input.recently_closed,
        }
    }
}

#[test]
fn source_derived_predicates_cover_all_48_independent_boolean_inputs() -> Result<(), String> {
    let source = fixed()?;
    let commands = collect(&source, source.text(pins::FILE_COMMANDS)?)?;
    let mut checked = 0;
    for command in commands {
        checked += check_command_inputs(command);
    }
    assert_eq!(checked, 48);
    Ok(())
}

fn check_command_inputs(command: super::super::model::CommandEligibility) -> usize {
    let mut checked = 0;
    for (workspace, active, recently_closed) in boolean_inputs() {
        let state = EligibilityInput {
            workspace,
            active,
            recently_closed,
        };
        let expected = match command.key {
            FileCommandKey::OpenWorkspace | FileCommandKey::OpenFileCurrent => true,
            FileCommandKey::CloseWorkspace => workspace,
            FileCommandKey::Save | FileCommandKey::CloseDocument => active,
            FileCommandKey::RestoreClosed => recently_closed,
        };
        assert_eq!(command.eligibility.accepts(state), expected);
        checked += 1;
    }
    checked
}

fn boolean_inputs() -> [(bool, bool, bool); 8] {
    [
        (false, false, false),
        (false, false, true),
        (false, true, false),
        (false, true, true),
        (true, false, false),
        (true, false, true),
        (true, true, false),
        (true, true, true),
    ]
}

#[test]
fn unknown_predicate_syntax_owners_and_inverted_guards_are_rejected() {
    for raw in [
        "|_| false",
        "|| true",
        "|state| foreign(state)",
        "|state| state.workspace.data.is_none()",
        "|state| state.foreign.active_doc_idx.is_some()",
        "|state| state.document.recently_closed_tabs.is_empty()",
        "|state| { side_effect(); state.document.active_doc_idx.is_some() }",
    ] {
        assert!(Eligibility::parse(raw).is_err(), "{raw}");
    }
}
