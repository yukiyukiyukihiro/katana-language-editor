use super::super::*;

pub(super) const TERMINAL_EFFECT_BODY: &str = r#"
        self.value = 1;
        if self.value > 0 {
            self.continue_edit();
        }
        match self.value { 0 => self.other_step(), _ => return }
        external::native_call();
        other.inner_call();
        let callback = || self.callback_step();
        dynamic_target()(self.value);
        println!("macro boundary");
    "#;

pub(super) fn terminal_effect_bytes(name: &str, body: &str) -> TestResult<(Vec<u8>, String, bool)> {
    let source = format!(
        "enum AppAction {{ Bold }} struct Editor; impl Editor {{ fn dispatch_action(&self, action: AppAction) {{ match action {{ AppAction::Bold => self.handle_bold(), _ => {{}} }} }} fn handle_bold(&self) {{ {body} }} }}"
    );
    let (state, _discovered, root) =
        scan_source_fixture(name, &[("src/lib.rs", &source)], "src/lib.rs")?;
    let artifact = crate::source_closure::action_origins::materialize_action_origins(
        test_manifest_root(),
        &state,
    );
    let route = artifact.actions[0].forward_route[0].clone();
    let bytes = serde_json::to_vec(&artifact)?;
    cleanup_dir(root)?;
    let unresolved = artifact
        .unresolved_action_origins
        .iter()
        .any(|entry| entry.contains("action origin remains unproven"));
    Ok((bytes, route, unresolved))
}

pub(super) fn assert_terminal_effect_route(route: &str) {
    for expected in [
        "terminal_effect_candidate=kind:direct_self_receiver_assignment",
        "terminal_effect_candidate=kind:same_implementation_continuation_call;syntax:self.continue_edit",
        "terminal_effect_candidate=kind:external_native_boundary;syntax:external::native_call",
        "terminal_effect_candidate=kind:return;syntax:return",
        "terminal_effect_candidate=kind:closure_boundary",
        "terminal_effect_candidate=kind:dynamic_boundary",
        "terminal_effect_candidate=kind:macro_boundary;syntax:println",
        "enclosing=if_branch:self.value > 0",
        "enclosing=match_branch:self.value",
        "trait or dynamic receiver call boundary",
        "unresolved import or external-native path call boundary",
        "multiple terminal-effect candidate facts",
    ] {
        assert!(route.contains(expected), "missing {expected}: {route}");
    }
}

pub(super) fn assert_terminal_effect_outputs_change(first: &[u8], body: &str) -> TestResult {
    let (changed_syntax, _, _) = terminal_effect_bytes(
        "terminal-candidates-syntax-change",
        &body.replace("continue_edit", "changed_edit"),
    )?;
    let (changed_span, _, _) =
        terminal_effect_bytes("terminal-candidates-span-change", &format!("\n{body}"))?;
    assert_ne!(first, changed_syntax);
    assert_ne!(first, changed_span);
    Ok(())
}

pub(super) fn assert_terminal_effect_zero(route: &str, unresolved: bool) {
    assert!(route.contains("no terminal-effect candidate facts"));
    assert!(route.contains("terminal_effect_candidate=none"));
    assert!(unresolved);
}

pub(super) const LITERAL_NONE_SOURCE: &str = r#"
        enum AppAction { Bold }
        struct Editor;
        impl Editor {
            fn dispatch_action(&self, action: AppAction) {
                match action { AppAction::Bold => self.handle_bold(), _ => {} }
            }
            fn handle_bold(&self, value: bool) {
                if value { None; }
                if value { None }
                if value { return None; }
                if value { Some(None) }
                if value { Option::None }
                if value { let marker = (); None }
                if value { let marker = (); return None; }
                match value { true => None, false => return None }
            }
        }
    "#;

pub(super) fn assert_literal_none_outcome_shapes(
    outcomes: &[crate::source_closure::scan_state::BranchOutcomeCandidate],
) {
    let then_shapes = outcomes
        .iter()
        .filter(|candidate| candidate.kind == "if_then")
        .map(|candidate| candidate.body_shape.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        then_shapes,
        [
            "fallthrough",
            "literal_none_tail",
            "literal_none_return",
            "fallthrough",
            "fallthrough",
            "fallthrough",
            "early_return",
        ]
    );
    let arm_shapes = outcomes
        .iter()
        .filter(|candidate| candidate.kind == "match_arm")
        .map(|candidate| candidate.body_shape.as_str())
        .collect::<Vec<_>>();
    assert_eq!(arm_shapes, ["literal_none_tail", "literal_none_return"]);
    assert!(outcomes.iter().all(|candidate| {
        candidate
            .unresolved
            .iter()
            .any(|reason| reason == "branch outcome semantic effect remains unresolved")
    }));
}
