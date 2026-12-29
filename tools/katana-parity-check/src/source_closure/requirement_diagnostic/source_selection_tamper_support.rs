use super::*;

pub(super) fn assert_source_tamper(
    captured: &DiagnosticCapture,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    requirements: &RequirementAnalysis,
    mut sources: Vec<(&str, &str, &str)>,
) -> Result<(), String> {
    let source = sources
        .iter_mut()
        .find(|(path, _, _)| *path == crate::source_closure::requirement_diagnostic::NAV)
        .ok_or("missing authenticated navigation source")?;
    source.2 = "fn tampered() {}";
    let result = source_selection::inspect(
        &requirements.source_leaf_candidates,
        &captured.source,
        branches,
        &requirements.all_bindings,
        &requirements.source_action_bindings,
        actions,
        &sources,
    );
    assert_rejected(result, "captured source SHA mismatch");
    Ok(())
}

pub(super) fn assert_report_tamper(
    captured: &DiagnosticCapture,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    requirements: &mut RequirementAnalysis,
    not_evaluated: &BTreeSet<&str>,
) -> Result<(), String> {
    let candidates = &mut requirements.source_leaf_candidates.candidates;
    let index = candidates
        .iter()
        .position(|candidate| not_evaluated.contains(candidate.identity_fingerprint.as_str()))
        .ok_or("missing unevaluated candidate")?;
    let original = candidates[index].clone();
    candidates[index].route.dispatch.span.push('0');
    assert_rejected(
        select_sources(captured, branches, actions, requirements),
        "candidate report differs",
    );
    requirements.source_leaf_candidates.candidates[index] = original.clone();
    requirements
        .source_leaf_candidates
        .candidates
        .push(original);
    assert_rejected(
        select_sources(captured, branches, actions, requirements),
        "duplicate source candidate",
    );
    requirements.source_leaf_candidates.candidates.pop();
    Ok(())
}

pub(super) fn assert_origin_tamper(
    captured: &DiagnosticCapture,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    requirements: &RequirementAnalysis,
) -> Result<(), String> {
    let mut actions = actions.clone();
    let candidate = requirements
        .source_leaf_candidates
        .candidates
        .first()
        .ok_or("missing source candidate")?;
    let id = format!("AppAction::{}", candidate.route.action_variant);
    actions
        .actions
        .iter_mut()
        .find(|origin| origin.action_id == id)
        .ok_or("missing source action origin")?
        .definition_span
        .clear();
    assert_rejected(
        select_sources(captured, branches, &actions, requirements),
        "action origin differs",
    );
    Ok(())
}

pub(super) fn assert_site_tamper(
    captured: &DiagnosticCapture,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    requirements: &RequirementAnalysis,
) -> Result<(), String> {
    let candidate = requirements
        .source_leaf_candidates
        .candidates
        .first()
        .ok_or("missing source candidate")?;
    let route = &candidate.route;
    let id = format!("AppAction::{}", route.action_variant);
    for (field, original, forged) in [
        ("action", id.as_str(), "AppAction::Forged"),
        ("file", route.construction.path.as_str(), "forged.rs"),
    ] {
        let mut tampered = actions.clone();
        tamper_same_site(&mut tampered, route, field, original, forged)?;
        assert_rejected(
            select_sources(captured, branches, &tampered, requirements),
            "action origin differs",
        );
    }
    Ok(())
}

pub(super) fn tamper_same_site(
    actions: &mut ActionOriginsArtifact,
    route: &SourceActionRouteCandidate,
    field: &str,
    original: &str,
    forged: &str,
) -> Result<(), String> {
    let id = format!("AppAction::{}", route.action_variant);
    let origin = actions
        .actions
        .iter_mut()
        .find(|origin| origin.action_id == id)
        .ok_or("missing source action origin")?;
    let marker = format!("span={}", route.construction.span);
    let mut changed = 0;
    for site in &mut origin.construction_sites {
        if site.split(';').any(|value| value == marker) {
            let before = site.clone();
            *site = site.replace(&format!("{field}={original}"), &format!("{field}={forged}"));
            assert_ne!(*site, before);
            assert!(site.split(';').any(|value| value == marker));
            changed += 1;
        }
    }
    assert!(changed > 0);
    Ok(())
}

pub(super) fn assert_rejected(result: Result<SourceSelection, String>, reason: &str) {
    assert!(matches!(result, Err(error) if error.contains(reason)));
}
