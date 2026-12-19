use super::{ReleaseGateAudit, assert_error_contains};

#[test]
fn publish_crates_waits_for_egui_visibility() -> Result<(), String> {
    ReleaseGateAudit::validate_publish_crate_visibility_ordering()
}

#[test]
fn publish_crates_ordering_fails_without_egui_visibility_wait() -> Result<(), String> {
    let original = crate::release_gate_sources::PUBLISH_CRATES;
    let source = original.replace("\nwait_for_crate katana-language-editor-egui\n", "\n");
    assert_ne!(source, original);
    let result = ReleaseGateAudit::validate_publish_crate_visibility_from_lines(
        &source.lines().collect::<Vec<_>>(),
    );
    assert_error_contains(result, "katana-language-editor-egui")
}
