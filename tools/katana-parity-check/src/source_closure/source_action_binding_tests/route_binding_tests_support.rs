use super::*;

pub(super) fn assert_candidate_membership(report: &SourceActionBindingReport) {
    assert!(report.candidates.len() >= 2);
    assert!(
        report
            .candidates
            .iter()
            .any(|candidate| !candidate.requirement_binding_ids.is_empty())
    );
    assert!(
        report
            .candidates
            .iter()
            .any(|candidate| candidate.requirement_binding_ids.is_empty())
    );
}
pub(super) fn assert_candidate_source_paths(report: &SourceActionBindingReport) {
    assert!(report.candidates.iter().all(|candidate| {
        candidate.definition.path == "crates/katana-ui/src/app_action.rs"
            && candidate.construction.path == "crates/katana-ui/src/editor.rs"
            && candidate.dispatch.path == "crates/katana-ui/src/dispatch.rs"
            && candidate.dispatch_variant_pattern.path == "crates/katana-ui/src/dispatch.rs"
    }));
}
pub(super) fn assert_candidate_source_hashes(
    facts: &FixtureFacts,
    report: &SourceActionBindingReport,
) {
    let source_hashes = facts
        .source
        .files
        .iter()
        .map(|file| (file.path.as_str(), file.sha256.as_str()))
        .collect::<std::collections::BTreeMap<_, _>>();
    assert!(report.candidates.iter().all(|candidate| {
        source_hashes.get(candidate.definition.path.as_str())
            == Some(&candidate.definition.sha256.as_str())
            && source_hashes.get(candidate.construction.path.as_str())
                == Some(&candidate.construction.sha256.as_str())
            && source_hashes.get(candidate.dispatch.path.as_str())
                == Some(&candidate.dispatch.sha256.as_str())
            && source_hashes.get(candidate.dispatch_variant_pattern.path.as_str())
                == Some(&candidate.dispatch_variant_pattern.sha256.as_str())
    }));
}
pub(super) fn assert_candidate_serialization(
    report: &SourceActionBindingReport,
) -> Result<(), Box<dyn std::error::Error>> {
    assert!(
        report
            .unresolved
            .iter()
            .all(|entry| !entry.reason.contains("passing"))
    );
    assert_eq!(
        report.branch_span_precision,
        "line_level_only; same_line_nesting_not_proven"
    );
    let _: SourceActionBindingReport = serde_json::from_value(serde_json::to_value(report)?)?;
    Ok(())
}
pub(super) fn add_unresolved_action_facts(
    state: &mut crate::source_closure::scan_state::ScanState,
) -> Result<(), Box<dyn std::error::Error>> {
    state.action_constructions.push(unresolved_action(
        "Alias::Unknown",
        "alias",
        "alias construction is unresolved",
    ));
    state.action_constructions.push(unresolved_action(
        "AppAction::Unknown",
        "macro",
        "macro construction is unresolved",
    ));
    let dispatch = state
        .dispatch_arms
        .first_mut()
        .ok_or("parsed fixture dispatch arm missing")?;
    dispatch
        .unresolved_reasons
        .push(String::from("dispatch handler resolution is unresolved"));
    Ok(())
}
pub(super) fn unresolved_action(
    syntax_path: &str,
    style: &str,
    reason: &str,
) -> ActionConstruction {
    ActionConstruction {
        file: "crates/katana-ui/src/editor.rs".into(),
        symbol: "emit".into(),
        span: "katana:crates/katana-ui/src/editor.rs:2:5-2:20".into(),
        syntax_path: syntax_path.into(),
        enum_name: "AppAction".into(),
        variant: None,
        style: style.into(),
        unresolved_reason: Some(reason.into()),
        input_origin_candidates: Vec::new(),
    }
}
pub(super) fn assert_unresolved_action_reasons(report: &SourceActionBindingReport) {
    assert!(report.unresolved.iter().any(|entry| {
        entry.kind == "unresolved_construction"
            && entry.reason == "alias construction is unresolved"
    }));
    assert!(report.unresolved.iter().any(|entry| {
        entry.kind == "unresolved_construction"
            && entry.reason == "macro construction is unresolved"
    }));
    assert!(report.unresolved.iter().any(|entry| {
        entry.kind == "unresolved_dispatch_arm"
            && entry.reason == "dispatch handler resolution is unresolved"
    }));
}
