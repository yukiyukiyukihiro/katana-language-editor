#![cfg(test)]

use super::{
    ByteSelection, FunctionalEditorHost, KucUiSelectionAvailability, KucUiSelectionPhase, Pass,
};

pub(super) fn verify_before(pass: &Pass, availability: KucUiSelectionAvailability) {
    assert_eq!(pass.before.phase(), KucUiSelectionPhase::BeforeInput);
    assert_eq!(pass.before.availability(), availability);
    assert_eq!(
        pass.before.snapshot().is_some(),
        availability == KucUiSelectionAvailability::FocusedEditable
    );
}

pub(super) fn verify_after(pass: &Pass, input_text: &str) {
    assert_eq!(pass.after.phase(), KucUiSelectionPhase::AfterInput);
    assert_eq!(
        pass.after_during_pass,
        KucUiSelectionAvailability::Provisional
    );
    assert_eq!(
        pass.after.availability(),
        KucUiSelectionAvailability::FocusedEditable
    );
    assert!(pass.after.snapshot().is_some());
    assert_eq!(
        pass.input_text, input_text,
        "input surface before host commands"
    );
    assert_eq!(
        pass.input_selection,
        ByteSelection::new(input_text.len(), input_text.len())
    );
}

pub(super) fn verify_host(pass: &Pass, host: &FunctionalEditorHost, expected: &str) {
    assert_eq!(pass.host_text, expected, "host after command effects");
    assert_eq!(
        host.state().text,
        expected,
        "live host after command effects"
    );
}
