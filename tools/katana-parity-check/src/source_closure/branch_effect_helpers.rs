use super::super::*;

pub(super) const BRANCH_OUTCOME_BODY: &str = r#"
        if value { } else { return; }
        if value { self.inner(); }
        match value {
            true if value => {},
            false => return,
            _ => { self.inner(); }
        }
        if value { match value { true => return, _ => {} } }
        let callback = || self.callback();
        dynamic_target()(value);
        other.inner();
        println!("boundary");
    "#;

pub(super) fn branch_outcome_bytes(
    name: &str,
    body: &str,
) -> TestResult<(
    Vec<u8>,
    String,
    crate::source_closure::scan_state::ScanState,
)> {
    let source = format!(
        "enum AppAction {{ Bold }} struct Editor; impl Editor {{ fn dispatch_action(&self, action: AppAction) {{ match action {{ AppAction::Bold => self.handle_bold(), _ => {{}} }} }} fn handle_bold(&self, value: bool) {{ {body} }} }}"
    );
    let (state, _discovered, root) =
        scan_source_fixture(name, &[("src/lib.rs", &source)], "src/lib.rs")?;
    let artifact = crate::source_closure::action_origins::materialize_action_origins(
        test_manifest_root(),
        &state,
    );
    let route = artifact.actions[0].forward_route.join("|");
    let bytes = serde_json::to_vec(&artifact)?;
    assert!(
        artifact
            .actions
            .iter()
            .all(|action| { action.origin_classification == "unresolved" })
    );
    cleanup_dir(root)?;
    Ok((bytes, route, state))
}

pub(super) fn assert_branch_outcome_facts(
    state: &crate::source_closure::scan_state::ScanState,
    route: &str,
) -> TestResult {
    let definition = state
        .method_definitions
        .iter()
        .find(|definition| definition.method == "handle_bold")
        .ok_or_else(|| test_error("handler definition missing"))?;
    let outcomes = &definition.branch_outcome_candidates;
    assert_branch_outcome_counts(outcomes);
    assert_branch_outcome_shapes(outcomes);
    assert_branch_outcome_source_facts(outcomes);
    assert_branch_route_facts(route);
    Ok(())
}

pub(super) fn assert_branch_outcome_counts(
    outcomes: &[crate::source_closure::scan_state::BranchOutcomeCandidate],
) {
    assert_eq!(
        outcomes
            .iter()
            .filter(|candidate| candidate.kind == "if_then")
            .count(),
        3
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|candidate| candidate.kind == "if_else")
            .count(),
        1
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|candidate| candidate.kind == "if_absent_else")
            .count(),
        2
    );
    assert_eq!(
        outcomes
            .iter()
            .filter(|candidate| candidate.kind == "match_arm")
            .count(),
        5
    );
}

pub(super) fn assert_branch_outcome_shapes(
    outcomes: &[crate::source_closure::scan_state::BranchOutcomeCandidate],
) {
    assert!(
        outcomes
            .iter()
            .any(|candidate| candidate.body_shape == "empty")
    );
    assert!(
        outcomes
            .iter()
            .any(|candidate| candidate.body_shape == "early_return")
    );
    assert!(
        outcomes
            .iter()
            .any(|candidate| candidate.body_shape == "fallthrough")
    );
    assert!(outcomes.iter().all(|candidate| {
        candidate.span.starts_with("katana:src/lib.rs:")
            && candidate.body_span.starts_with("katana:src/lib.rs:")
            && candidate
                .unresolved
                .iter()
                .any(|reason| reason == "branch outcome semantic effect remains unresolved")
    }));
}

pub(super) fn assert_branch_outcome_source_facts(
    outcomes: &[crate::source_closure::scan_state::BranchOutcomeCandidate],
) {
    assert!(outcomes.iter().any(|candidate| {
        candidate.syntax.contains("true if value =>")
            && candidate
                .unresolved
                .iter()
                .any(|reason| reason.contains("semantic effect"))
    }));
    assert!(outcomes.iter().any(|candidate| {
        !candidate.enclosing_outcome_syntax.is_empty()
            && candidate
                .terminal_effect_candidates
                .iter()
                .any(|terminal| terminal.kind == "return")
    }));
}

pub(super) fn assert_branch_route_facts(route: &str) {
    for expected in [
        "closure boundary",
        "dynamic call boundary",
        "trait or dynamic receiver call boundary",
        "macro boundary",
        "branch_outcome_candidate=kind:if_then",
        "branch_outcome_candidate=kind:if_else",
        "branch_outcome_candidate=kind:if_absent_else",
        "branch_outcome_candidate=kind:match_arm",
        "resolution=unresolved",
    ] {
        assert!(route.contains(expected), "missing {expected}: {route}");
    }
}

pub(super) fn assert_branch_outcome_outputs_change(first: &[u8], body: &str) -> TestResult {
    let (identical, _, _) = branch_outcome_bytes("branch-outcomes-identical", body)?;
    let (changed_syntax, _, _) = branch_outcome_bytes(
        "branch-outcomes-syntax-change",
        &body.replace("callback", "changed_callback"),
    )?;
    let (changed_span, _, _) =
        branch_outcome_bytes("branch-outcomes-span-change", &format!("\n{body}"))?;
    assert_eq!(first, identical);
    assert_ne!(first, changed_syntax);
    assert_ne!(first, changed_span);
    Ok(())
}
