use super::SearchState;
use crate::{FunctionalEditorHost, HostError, effects::HostEffectApplier, event_batch::EventBatch};
use katana_ui_core::molecule::{
    command_chrome::{CommandChromeSearchAction, CommandChromeSearchStrip},
    structured::{SearchControlStrip, SearchControlStripAction, SearchReplaceScope},
};

mod fixture;
use fixture::SearchFile;
type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn zero_unknown_and_invalid_active_results_disable_replace_metadata() {
    let state = SearchState::default();
    for (count, active, reason) in [
        (Some(0), None, "No matches"),
        (None, None, "Search results unavailable"),
        (Some(1), None, "No active search match"),
        (Some(1), Some(1), "No active search match"),
    ] {
        let presentation = state.presentation(count, active, false, None);
        assert!(!presentation.value.capabilities.replace.is_available());
        assert_eq!(
            presentation.value.capabilities.replace.disabled_reason(),
            Some(reason)
        );
    }
    assert!(
        state
            .presentation(Some(1), Some(0), false, None)
            .value
            .capabilities
            .replace
            .is_available()
    );
}

#[test]
fn readonly_and_regex_reasons_keep_their_existing_priority() {
    let mut state = SearchState::default();
    assert_eq!(
        state
            .presentation(Some(0), None, true, None)
            .value
            .capabilities
            .replace
            .disabled_reason(),
        Some("Read-only document")
    );
    state.validation_error = Some("invalid".into());
    let presentation = state.presentation(None, None, true, None);
    assert_eq!(
        presentation.value.capabilities.replace.disabled_reason(),
        Some("Invalid search expression")
    );
    assert_eq!(
        presentation.value.capabilities.navigation.disabled_reason(),
        Some("Invalid search expression")
    );
}

#[test]
fn disabled_kuc_replace_action_emits_no_host_event_or_file_effect() -> TestResult {
    let case = SearchFile::new()?;
    for scope in [SearchReplaceScope::One, SearchReplaceScope::All] {
        let mut control = case.control()?;
        let events = control.apply_action(CommandChromeSearchAction::Strip {
            action: SearchControlStripAction::Replace(scope),
        });
        assert!(events.is_empty());
        case.dispatch_search(events)?;
        case.unchanged()?;
    }
    Ok(())
}

#[test]
fn forged_backend_replace_request_remains_fail_closed() -> TestResult {
    let case = SearchFile::new()?;
    let error = case.replace_direct(SearchReplaceScope::One);
    assert!(matches!(error, Err(HostError::NoActiveSearchMatch)));
    case.unchanged()?;
    Ok(())
}

#[test]
fn missing_results_disable_model_and_backend_remains_typed_rejection() -> TestResult {
    let case = SearchFile::new()?;
    case.host.shared().borrow_mut().search_results = None;
    let mut control = case.control()?;
    assert!(!control.capabilities_model().replace.is_available());
    assert!(
        control
            .apply_action(CommandChromeSearchAction::Strip {
                action: SearchControlStripAction::Replace(SearchReplaceScope::One),
            })
            .is_empty()
    );
    assert!(matches!(
        case.replace_direct(SearchReplaceScope::One),
        Err(HostError::MissingSearchResults)
    ));
    case.unchanged()?;
    Ok(())
}

#[test]
fn zero_result_next_previous_stay_navigation_noops() -> TestResult {
    use katana_ui_core::molecule::structured::SearchNavigationDirection;
    let case = SearchFile::new()?;
    for direction in [
        SearchNavigationDirection::Next,
        SearchNavigationDirection::Previous,
    ] {
        case.navigate(direction)?;
        case.unchanged()?;
        assert!(
            case.host
                .shared()
                .borrow()
                .search_navigation
                .pending()
                .is_none()
        );
    }
    Ok(())
}
