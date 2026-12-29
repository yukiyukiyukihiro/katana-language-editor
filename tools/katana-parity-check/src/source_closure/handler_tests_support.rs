use super::*;

pub(super) fn assert_bold_dispatch_route(artifact: &ActionOriginsArtifact) -> TestResult {
    let bold = artifact
        .actions
        .iter()
        .find(|action| action.action_id == "AppAction::Bold")
        .ok_or_else(|| test_error("bold action missing"))?;
    assert_eq!(bold.forward_route.len(), 2);
    assert!(
        bold.forward_route
            .iter()
            .any(|route| route.contains("action=AppAction::Bold")
                && route.contains("handlers=self_handle_bold"))
    );
    assert!(bold.forward_route.iter().any(|route| {
        route.contains("variant_pattern_span=katana:src/lib.rs:")
            && route.contains("handlers=self_handle_link")
            && route.contains("nested condition")
    }));
    Ok(())
}
pub(super) fn assert_other_dispatch_routes(artifact: &ActionOriginsArtifact) -> TestResult {
    let link = artifact
        .actions
        .iter()
        .find(|action| action.action_id == "AppAction::Link")
        .ok_or_else(|| test_error("link action missing"))?;
    assert_eq!(link.forward_route.len(), 1);
    assert!(link.forward_route[0].contains("handlers=self_handle_link"));
    let other = artifact
        .actions
        .iter()
        .find(|action| action.action_id == "AppAction::Other")
        .ok_or_else(|| test_error("other action missing"))?;
    assert!(other.forward_route[0].contains("multiple direct handler calls"));
    assert!(
        artifact
            .unresolved_action_origins
            .iter()
            .any(|entry| entry.contains("dispatch_fallthrough_unresolved")
                && entry.contains("fallthrough target"))
    );
    assert!(artifact.unresolved_action_origins.iter().all(
        |entry| entry.contains("unproven") || entry.contains("dispatch_fallthrough_unresolved")
    ));
    Ok(())
}
pub(super) fn assert_incompatible_handlers_are_unresolved() -> TestResult {
    for (name, method_definition, expected) in [
        (
            "duplicate",
            "fn handle_bold(&self) {} fn handle_bold(&mut self) {}",
            "duplicate inherent",
        ),
        ("missing", "", "missing inherent"),
        (
            "trait-only",
            "trait Handles { fn handle_bold(&self); }",
            "trait-only",
        ),
        (
            "receiver",
            "fn handle_bold(self: Box<Editor>) {}",
            "receiver-incompatible",
        ),
        ("static", "fn handle_bold(value: u8) {}", "static inherent"),
    ] {
        assert_unresolved_handler_definition(name, method_definition, expected)?;
    }
    Ok(())
}
pub(super) fn assert_unresolved_handler_definition(
    name: &str,
    method: &str,
    expected: &str,
) -> TestResult {
    let source = if method.starts_with("trait") {
        "enum AppAction { Bold } struct Editor; trait Handles { fn handle_bold(&self); } impl Editor { fn dispatch_action(&self, action: AppAction) { match action { AppAction::Bold => self.handle_bold(), _ => {} } } }".to_string()
    } else {
        inherent_handler_source(method)
    };
    let (artifact, root) = handler_artifact(name, &source)?;
    let route = &artifact.actions[0].forward_route[0];
    assert!(route.contains(expected), "{name}");
    assert!(route.contains("handler_definition=unresolved"));
    cleanup_dir(root)
}
pub(super) fn inherent_handler_source(method: &str) -> String {
    format!(
        "enum AppAction {{ Bold }} struct Editor; impl Editor {{ fn dispatch_action(&self, action: AppAction) {{ match action {{ AppAction::Bold => self.handle_bold(), _ => {{}} }} }} {method} }}"
    )
}
pub(super) fn handler_artifact(
    name: &str,
    source: &str,
) -> TestResult<(ActionOriginsArtifact, PathBuf)> {
    let (state, _discovered, root) =
        scan_source_fixture(name, &[("src/lib.rs", source)], "src/lib.rs")?;
    let artifact = crate::source_closure::action_origins::materialize_action_origins(
        test_manifest_root(),
        &state,
    );
    Ok((artifact, root))
}
pub(super) fn handler_definition_bytes(name: &str, method: &str) -> TestResult<Vec<u8>> {
    let (artifact, root) = handler_artifact(name, &inherent_handler_source(method))?;
    assert!(
        artifact
            .actions
            .iter()
            .all(|action| action.origin_classification == "unresolved")
    );
    assert!(
        artifact
            .unresolved_action_origins
            .iter()
            .any(|entry| { entry.contains("terminal_effect_candidate=") })
    );
    assert!(
        artifact
            .unresolved_action_origins
            .iter()
            .any(|entry| entry.contains("action origin remains unproven"))
    );
    let bytes = serde_json::to_vec(&artifact)?;
    cleanup_dir(root)?;
    Ok(bytes)
}
