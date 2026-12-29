use super::*;

pub(super) fn continuation_route_bytes(
    name: &str,
    source: &str,
) -> TestResult<(
    Vec<u8>,
    String,
    crate::source_closure::model::ActionOriginsArtifact,
)> {
    let (state, _discovered, root) =
        scan_source_fixture(name, &[("src/lib.rs", source)], "src/lib.rs")?;
    let artifact = crate::source_closure::action_origins::materialize_action_origins(
        test_manifest_root(),
        &state,
    );
    let route = artifact.actions[0].forward_route.join("|");
    let bytes = serde_json::to_vec(&artifact)?;
    cleanup_dir(root)?;
    Ok((bytes, route, artifact))
}
pub(super) fn assert_unique_continuation_route(
    route: &str,
    artifact: &crate::source_closure::model::ActionOriginsArtifact,
) -> TestResult {
    assert!(route.contains("same_implementation_continuation_route;status=provisional"));
    for expected in [
        "call_syntax=self.finish",
        "call_span=katana:src/lib.rs:",
        "source_definition_span=katana:src/lib.rs:",
        "target_definition_span=katana:src/lib.rs:",
        "implementation=inherent:Editor",
    ] {
        assert!(route.contains(expected), "missing {expected}: {route}");
    }
    assert!(
        artifact
            .actions
            .iter()
            .all(|action| action.origin_classification == "unresolved")
    );
    assert!(
        artifact
            .actions
            .iter()
            .all(|action| action.kle_leafs.is_empty())
    );
    Ok(())
}
pub(super) fn assert_route_bytes_are_sensitive(
    first: &[u8],
    identical: &[u8],
    changed_syntax: &[u8],
    changed_span: &[u8],
) {
    assert_eq!(first, identical);
    assert_ne!(first, changed_syntax);
    assert_ne!(first, changed_span);
}
pub(super) fn assert_unresolved_continuation_cases() -> TestResult {
    for (name, body, expected) in UNRESOLVED_CONTINUATION_CASES {
        let source = if *name == "continuation-cross-impl" {
            format!(
                "enum AppAction {{ Bold }} struct Editor; struct Other; impl Editor {{ fn dispatch_action(&self, action: AppAction) {{ match action {{ AppAction::Bold => self.handle_bold(), _ => {{}} }} }} {body} }} impl Other {{ fn finish(&self) {{ return; }} }}"
            )
        } else {
            format!(
                "enum AppAction {{ Bold }} struct Editor; impl Editor {{ fn dispatch_action(&self, action: AppAction) {{ match action {{ AppAction::Bold => self.handle_bold(), _ => {{}} }} }} {body} }}"
            )
        };
        let (_bytes, route, artifact) = continuation_route_bytes(name, &source)?;
        assert!(route.contains(expected), "missing {expected}: {route}");
        assert!(
            artifact
                .actions
                .iter()
                .all(|action| action.origin_classification == "unresolved")
        );
    }
    Ok(())
}
pub(super) fn assert_handler_body_route_facts(route: &str) -> TestResult {
    for expected in [
        "handler_body_fact=kind:cfg",
        "handler_body_fact=kind:direct_method_call;syntax:self.read_value",
        "handler_body_fact=kind:assignment",
        "handler_body_fact=kind:if_branch",
        "handler_body_fact=kind:match_branch",
        "handler_body_fact=kind:closure_boundary",
        "handler_body_fact=kind:macro_boundary;syntax:println",
        "handler_body_fact=kind:return;syntax:early_return",
        "unresolved import or external-native path call boundary",
        "trait or dynamic receiver call boundary",
        "closure boundary",
        "macro boundary",
        "multiple terminal-looking return facts",
        "handler body final effect remains unclassified",
    ] {
        assert!(route.contains(expected), "missing {expected}: {route}");
    }
    assert!(route.contains("span=katana:src/lib.rs:"), "{route}");
    Ok(())
}
pub(super) fn assert_handler_body_unresolved_origin(
    artifact: &crate::source_closure::model::ActionOriginsArtifact,
) {
    assert!(
        artifact
            .unresolved_action_origins
            .iter()
            .any(|entry| { entry.contains("AppAction::Bold") && entry.contains("unproven") })
    );
}
