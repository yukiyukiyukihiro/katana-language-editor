#![cfg(test)]

use super::TestResult;

#[path = "tab_effects/cases.rs"]
mod cases;

#[test]
fn tab_effect_reports_keep_typed_payload_classification_and_fifo_order() -> TestResult {
    cases::tab_effect_reports_keep_typed_payload_classification_and_fifo_order()
}

#[test]
fn close_unavailability_is_not_hidden_by_empty_detail_vectors() -> TestResult {
    cases::close_unavailability_is_not_hidden_by_empty_detail_vectors()
}
