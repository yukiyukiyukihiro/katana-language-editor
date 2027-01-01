#[path = "source_selection_tests_support.rs"]
mod support;
use support::*;
#[path = "source_selection_tamper_support.rs"]
mod tamper_support;
use std::collections::BTreeSet;
use tamper_support::*;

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
