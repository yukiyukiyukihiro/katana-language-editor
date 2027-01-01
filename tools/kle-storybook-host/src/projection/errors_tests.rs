use super::LeaseFactory;
use crate::{ClipboardError, HostError, StorageError};
use std::cell::RefCell;

#[path = "errors_tests/clean_save_notice.rs"]
mod clean_save_notice;
#[path = "errors_tests/readonly_markdown_notice.rs"]
mod readonly_markdown_notice;
#[path = "errors_tests/search_navigation_notice.rs"]
mod search_navigation_notice;

#[test]
fn storage_rejection_is_observable_without_fatal_transport_failure() {
    let errors = RefCell::new(None);
    let result = LeaseFactory::record_effect_result(
        &errors,
        Err(HostError::Storage(StorageError::Unconfigured)),
        true,
    );
    assert!(result.is_ok());
    assert!(errors.borrow().is_some());
}

#[test]
fn clipboard_io_rejection_is_observable_without_closing_the_root() {
    for error in [
        ClipboardError::Unconfigured,
        ClipboardError::Backend {
            source: arboard::Error::ContentNotAvailable,
        },
    ] {
        let errors = RefCell::new(None);
        assert!(
            LeaseFactory::record_effect_result(&errors, Err(HostError::Clipboard(error)), true)
                .is_ok()
        );
        assert!(errors.borrow().is_some());
    }
}

#[test]
fn stale_clipboard_selection_is_not_an_expected_io_rejection() {
    let errors = RefCell::new(None);
    assert!(
        LeaseFactory::record_effect_result(&errors, Err(HostError::StaleClipboardSelection), true,)
            .is_err()
    );
    assert!(errors.borrow().is_some());
}

#[test]
fn missing_final_selection_remains_a_protocol_failure() {
    let errors = RefCell::new(None);
    assert!(
        LeaseFactory::record_effect_result(&errors, Err(HostError::MissingFinalSelection), true,)
            .is_err()
    );
    assert!(errors.borrow().is_some());
}

#[test]
fn ui_lifecycle_does_not_clear_rejection_but_successful_action_does() {
    let errors = RefCell::new(Some("save rejected".to_owned()));
    assert!(LeaseFactory::record_effect_result(&errors, Ok(()), false).is_ok());
    assert_eq!(errors.borrow().as_deref(), Some("save rejected"));
    assert!(LeaseFactory::record_effect_result(&errors, Ok(()), true).is_ok());
    assert!(errors.borrow().is_none());
}
