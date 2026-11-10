#![cfg(test)]

#[path = "rendered_root_tests/support/mod.rs"]
pub(crate) mod support;

#[test]
fn rendered_gutter_scroll_round_trip_preserves_dirty_file_and_history()
-> Result<(), Box<dyn std::error::Error>> {
    support::exercise(false, true)
}

#[test]
fn rendered_gutter_scroll_round_trip_preserves_read_only_file_and_notice()
-> Result<(), Box<dyn std::error::Error>> {
    support::exercise(true, false)
}
