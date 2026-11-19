use std::collections::BTreeSet;

use serde_json::Value;

use super::{
    super::{
        analysis::capture_source, checkout::verify_checkout, inputs, reviewed_popup_candidates,
        reviewed_tab_activation_candidates, reviewed_tab_drag_candidates,
        reviewed_tab_menu_candidates,
    },
    ActionOriginsArtifact, BranchCatalogArtifact, DiagnosticCapture, RequirementAnalysis,
    SourceSelection, StructuredLeafCandidatesReport, select_sources, source_artifacts,
    source_selection,
};
use crate::capability_manifest::capability_manifest_test_fixtures::FixtureBuilder;
use crate::source_closure::fixed_reference::create_test_fixed_reference_checkout;
use crate::source_closure::generic_interaction_mapping::GenericInteractionMapping;
use crate::source_closure::source_action_binding::SourceActionRouteCandidate;

#[test]
fn fixed_source_partition_matches_shared_tab_selectors() -> Result<(), String> {
    let owned = FixtureBuilder::root()?;
    let checkout = owned.path().join("katana");
    create_test_fixed_reference_checkout(&checkout)?;
    let root = checkout.canonicalize().map_err(|error| error.to_string())?;
    verify_checkout(&root)?;
    let captured = capture_source(&root, inputs::read(&root)?)?;
    let (branches, actions) = source_artifacts(&captured)?;
    let mut requirements = RequirementAnalysis::collect(&captured, &branches)?;
    let diagnostic = select_sources(&captured, &branches, &actions, &requirements)?;
    let output = serde_json::to_value(diagnostic).map_err(|error| error.to_string())?;
    let sources = captured.authenticated_sources()?;
    assert_output(&output, &requirements.source_leaf_candidates, &sources)?;
    assert_source_tamper(&captured, &branches, &actions, &requirements, sources)?;
    let not_evaluated = ids(&output, "not_evaluated")?;
    assert_report_tamper(
        &captured,
        &branches,
        &actions,
        &mut requirements,
        &not_evaluated,
    )?;
    assert_origin_tamper(&captured, &branches, &actions, &requirements)?;
    assert_site_tamper(&captured, &branches, &actions, &requirements)?;
    captured.verify_unchanged(&root)
}

fn assert_output(
    output: &Value,
    report: &StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<(), String> {
    let matched = ids(output, "matched_by_tab_selector")?;
    let not_evaluated = ids(output, "not_evaluated")?;
    let all: BTreeSet<_> = report
        .candidates
        .iter()
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect();
    assert_eq!(report.candidates.len(), 182);
    assert_eq!(all.len(), 182);
    assert_eq!(matched.len(), 22);
    assert_eq!(matched, selected_ids(report, sources)?);
    assert!(matched.is_disjoint(&not_evaluated));
    assert_eq!(
        matched
            .union(&not_evaluated)
            .copied()
            .collect::<BTreeSet<_>>(),
        all
    );
    assert_diagnostic_shape(output, &report.fingerprint)
}

fn selected_ids<'a>(
    report: &'a StructuredLeafCandidatesReport,
    sources: &[(&str, &str, &str)],
) -> Result<BTreeSet<&'a str>, String> {
    Ok(reviewed_popup_candidates(report, sources)?
        .into_iter()
        .chain(reviewed_tab_menu_candidates(report, sources)?)
        .chain(reviewed_tab_activation_candidates(report, sources)?)
        .chain(reviewed_tab_drag_candidates(report, sources)?)
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect())
}

fn assert_diagnostic_shape(output: &Value, fingerprint: &str) -> Result<(), String> {
    let fields = output
        .as_object()
        .ok_or("source selection must be an object")?;
    assert_eq!(fields.len(), 7);
    assert_eq!(
        output["schema"],
        "kle.reviewed-source-selection-diagnostic.v1"
    );
    assert_eq!(output["source_candidates_fingerprint"], fingerprint);
    assert_eq!(output["diagnostic_only"], true);
    assert_eq!(output["execution_performed"], false);
    assert_eq!(output["passing_claimed"], false);
    assert!(serde_json::from_value::<GenericInteractionMapping>(output.clone()).is_err());
    Ok(())
}

fn ids<'a>(output: &'a Value, field: &str) -> Result<BTreeSet<&'a str>, String> {
    let list = output[field]
        .as_array()
        .ok_or("missing source candidate ID list")?;
    let ids = list
        .iter()
        .map(|id| id.as_str().ok_or("non-string ID"))
        .collect::<Result<BTreeSet<_>, _>>()?;
    assert_eq!(ids.len(), list.len());
    Ok(ids)
}

fn assert_source_tamper(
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

fn assert_report_tamper(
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

fn assert_origin_tamper(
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
    let origin = actions
        .actions
        .iter_mut()
        .find(|origin| origin.action_id == id)
        .ok_or("missing source action origin")?;
    origin.definition_span.clear();
    assert_rejected(
        select_sources(captured, branches, &actions, requirements),
        "action origin differs",
    );
    Ok(())
}

fn assert_site_tamper(
    captured: &DiagnosticCapture,
    branches: &BranchCatalogArtifact,
    actions: &ActionOriginsArtifact,
    requirements: &RequirementAnalysis,
) -> Result<(), String> {
    let report = &requirements.source_leaf_candidates;
    let candidate = report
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

fn tamper_same_site(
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

fn assert_rejected(result: Result<SourceSelection, String>, reason: &str) {
    assert!(matches!(result, Err(error) if error.contains(reason)));
}
