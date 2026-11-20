use super::{
    super::{analysis::capture_source, inputs},
    RequirementAnalysis, source_artifacts,
};
use crate::source_closure::{
    fixed_reference::fixed_reference_root, source_action_binding::SourceActionRouteCandidate,
    static_command::diagnostic_scanner_population,
};

#[path = "diagnostic_tests/core.rs"]
mod core;
#[path = "diagnostic_tests/fingerprints.rs"]
mod fingerprints;
#[path = "diagnostic_tests/mutations.rs"]
mod mutations;
#[path = "diagnostic_tests/routes.rs"]
mod routes;
use core::{assert_population_order_invariant, assert_wire, draft};
use fingerprints::{rehash, snapshots};
use mutations::{
    add_fifth_route, add_sixth_route, remove_save, swap_arm, swap_construction_owner,
    swap_route_dispatch,
};
use routes::assert_routes;

type RouteMutation = fn(&mut Vec<SourceActionRouteCandidate>) -> Result<(), String>;
type AnalysisMutation = fn(&mut RequirementAnalysis) -> Result<(), String>;
const ROUTE_MUTATION_COUNT: usize = 7;

#[test]
fn sdk_save_draft_keeps_real_raw_populations_and_has_no_candidate_authority() -> Result<(), String>
{
    let root = fixed_reference_root()?;
    let captured = capture_source(root, inputs::read(root)?)?;
    let (branches, _) = source_artifacts(&captured)?;
    let analysis = RequirementAnalysis::collect(&captured, &branches)?;
    let before = snapshots(&analysis)?;
    let output = draft(root, &captured.requirements, &analysis)?;
    assert_wire(&output)?;
    assert_routes(&output, &analysis, &captured, &branches)?;
    assert_eq!(snapshots(&analysis)?, before);
    assert_eq!(draft(root, &captured.requirements, &analysis)?, output);
    assert_population_order_invariant(root, &captured.requirements, analysis, &output)?;
    Ok(())
}

#[test]
fn rehashed_wrong_dispatch_and_zero_ref_populations_are_rejected() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let captured = capture_source(root, inputs::read(root)?)?;
    let (branches, _) = source_artifacts(&captured)?;
    let mutations: [RouteMutation; ROUTE_MUTATION_COUNT] = [
        |routes| swap_arm(routes),
        remove_save,
        add_fifth_route,
        add_sixth_route,
        |routes| swap_construction_owner(routes),
        |routes| swap_route_dispatch(routes, "CloseWorkspace", "PickOpenFileInCurrentWorkspace"),
        |routes| swap_route_dispatch(routes, "RestoreClosedDocument", "SaveDocument"),
    ];
    for mutation in mutations {
        let mut analysis = RequirementAnalysis::collect(&captured, &branches)?;
        mutation(&mut analysis.source_action_bindings.candidates)?;
        rehash(&mut analysis)?;
        assert!(matches!(
            draft(root, &captured.requirements, &analysis),
            Err(error) if error.contains("canonical records") || error.contains("PopulationMismatch")
        ));
    }
    Ok(())
}

#[test]
fn rehashed_structured_identity_and_body_are_rejected_as_foreign_parents() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let captured = capture_source(root, inputs::read(root)?)?;
    let (branches, _) = source_artifacts(&captured)?;
    for mutation in [
        foreign_identity,
        foreign_action_body,
        foreign_requirement_parent,
    ] {
        assert_rehashed_foreign_parent(root, &captured, &branches, mutation)?;
    }
    Ok(())
}

fn assert_rehashed_foreign_parent(
    root: &std::path::Path,
    captured: &crate::source_closure::requirement_diagnostic::analysis::DiagnosticCapture,
    branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
    mutation: AnalysisMutation,
) -> Result<(), String> {
    let mut analysis = RequirementAnalysis::collect(captured, branches)?;
    mutation(&mut analysis)?;
    rehash(&mut analysis)?;
    assert!(matches!(
        draft(root, &captured.requirements, &analysis),
        Err(error) if error.contains("canonical records")
    ));
    Ok(())
}

fn foreign_identity(analysis: &mut RequirementAnalysis) -> Result<(), String> {
    analysis
        .source_leaf_candidates
        .candidates
        .first_mut()
        .ok_or("missing structured candidate")?
        .identity_fingerprint = "foreign-identity".into();
    Ok(())
}

fn foreign_action_body(analysis: &mut RequirementAnalysis) -> Result<(), String> {
    analysis
        .source_leaf_candidates
        .candidates
        .first_mut()
        .ok_or("missing structured candidate")?
        .route
        .action_variant = "ForeignAction".into();
    Ok(())
}

fn foreign_requirement_parent(analysis: &mut RequirementAnalysis) -> Result<(), String> {
    analysis
        .all_bindings
        .bindings
        .first_mut()
        .ok_or("missing requirement binding")?
        .requirement_id = "foreign-requirement-parent".into();
    Ok(())
}

#[test]
fn exact_raw_join_rejects_a_same_count_foreign_dispatch() -> Result<(), String> {
    let root = fixed_reference_root()?;
    let captured = capture_source(root, inputs::read(root)?)?;
    let (branches, _) = source_artifacts(&captured)?;
    let mut analysis = RequirementAnalysis::collect(&captured, &branches)?;
    swap_arm(&mut analysis.source_action_bindings.candidates)?;
    assert!(matches!(
        diagnostic_scanner_population(root, &analysis.source_action_bindings),
        Err(error) if error.contains("no exact raw T3 AST join")
    ));
    Ok(())
}
