use super::*;

pub(super) fn assert_candidate_kind(
    artifact: &crate::source_closure::model::ActionOriginsArtifact,
    action_id: &str,
    expected: &str,
) -> TestResult {
    let action = artifact
        .actions
        .iter()
        .find(|action| action.action_id == action_id)
        .ok_or("action")?;
    assert_eq!(action.origin_classification, "unresolved");
    assert!(
        action
            .forward_route
            .iter()
            .any(|route| route.contains("input_origin_candidate")
                && route.contains(expected)
                && route.contains("unresolved=")),
        "missing {expected} for {action_id}: {:?}",
        action.forward_route
    );
    Ok(())
}
pub(super) fn assert_unresolved_entries(
    artifact: &crate::source_closure::model::ActionOriginsArtifact,
    expected_entries: &[&str],
    description: &str,
) -> TestResult {
    for expected in expected_entries {
        assert!(
            artifact
                .unresolved_action_origins
                .iter()
                .any(|entry| entry.contains(expected)),
            "{description} {expected}: {:?}",
            artifact.unresolved_action_origins
        );
    }
    Ok(())
}
pub(super) fn assert_all_actions_unresolved(
    artifact: &crate::source_closure::model::ActionOriginsArtifact,
) {
    assert!(
        artifact
            .actions
            .iter()
            .all(|action| action.origin_classification == "unresolved")
    );
}
