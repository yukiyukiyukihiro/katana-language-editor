#![cfg(test)]

use super::{model::SourceDisposition, *};
use crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::tests::OpenFixture;

#[test]
fn raw_population_preserved_with_seven_source_resolutions_and_no_execution() -> Result<(), String> {
    let context = semantic::ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let binding = &fixture.binding;
    let before =
        hash(&(&binding.t2, &binding.t3, &binding.structured)).map_err(|e| e.to_string())?;
    let validated = fixture.validated(&context)?;
    let reference = validated.source_reference()?;
    assert_resolutions(reference);
    let sources = binding.branch_scopes.validated_source_bytes(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    assert_raw_population(binding, &sources)?;
    assert_eq!(
        before,
        hash(&(&binding.t2, &binding.t3, &binding.structured)).map_err(|e| e.to_string())?
    );
    assert!(
        !binding
            .source_completeness_with_reference(reference)?
            .is_empty()
    );
    Ok(())
}

fn assert_raw_population(
    binding: &crate::source_closure::canonical_leaf_binding::CanonicalLeafBindingEvidence,
    sources: &[crate::source_closure::branch_catalog::ValidatedScopeSourceBytes<'_>],
) -> Result<(), String> {
    assert_eq!(binding.t2.unresolved.len(), 8);
    assert_eq!(binding.t2.unbound_branches.len(), 7659);
    assert_eq!(binding.structured.candidates.len(), 182);
    let tab = reviewed_tab_count(&binding.structured, sources)?;
    assert_eq!(tab, 22);
    assert_eq!(binding.structured.candidates.len() - tab, 160);
    assert_eq!(
        serde_json::to_vec(&binding.t2.unresolved).map_err(|e| e.to_string())?,
        serde_json::to_vec(&binding.structured.requirement_unresolved).map_err(|e| e.to_string())?
    );
    Ok(())
}

fn reviewed_tab_count(
    report: &crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport,
    sources: &[crate::source_closure::branch_catalog::ValidatedScopeSourceBytes<'_>],
) -> Result<usize, String> {
    use crate::source_closure::requirement_diagnostic as diagnostic;

    let mut selected = diagnostic::reviewed_popup_candidates(report, sources)?;
    selected.extend(diagnostic::reviewed_tab_menu_candidates(report, sources)?);
    selected.extend(diagnostic::reviewed_tab_activation_candidates(
        report, sources,
    )?);
    selected.extend(diagnostic::reviewed_tab_drag_candidates(report, sources)?);
    let ids = selected
        .iter()
        .map(|candidate| candidate.identity_fingerprint.as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(ids.len(), selected.len());
    assert_eq!(
        hash(&ids).map_err(|e| e.to_string())?,
        "sha256:fdb7478ceba2dcf7e2d46f8ca1a6ce5abb45f251b15b284f8660d5c026eb178f"
    );
    Ok(ids.len())
}

#[test]
fn validated_reference_rejects_final_binding_reuse() -> Result<(), String> {
    let context = semantic::ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let validated = fixture.validated(&context)?;
    let reference = validated.source_reference()?;
    reference.require_binding(&fixture.binding)?;
    let mut changed = fixture.binding.clone();
    changed.source_analysis_revision.push('x');
    assert!(reference.require_binding(&changed).is_err());
    Ok(())
}

fn assert_resolutions(reference: &ValidatedReferenceClosure) {
    assert_eq!(reference.value.records.len(), 8);
    assert_eq!(
        reference
            .value
            .records
            .iter()
            .map(|row| row.edges.len())
            .sum::<usize>(),
        12
    );
    assert_eq!(
        reference
            .value
            .records
            .iter()
            .filter(|row| matches!(
                row.disposition,
                SourceDisposition::ProvenanceVerified { .. }
            ))
            .count(),
        6
    );
    assert_routes(reference);
    assert_open_reference(reference);
}

fn assert_open_reference(reference: &ValidatedReferenceClosure) {
    assert_eq!(reference.residuals().len(), 0);
    assert!(
        reference
            .value
            .records
            .iter()
            .any(
                |row| row.key.requirement_id == "shortcut.command-inventory-family"
                    && matches!(
                        row.disposition,
                        SourceDisposition::StaticCommandFamilyVerified { .. }
                    )
            )
    );
}

fn assert_routes(reference: &ValidatedReferenceClosure) {
    let routes = reference
        .value
        .records
        .iter()
        .filter_map(|row| match &row.disposition {
            SourceDisposition::RoutesVerified { routes } => Some(routes),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(routes.len(), 1);
    assert_eq!(routes[0].len(), 3);
}

#[test]
fn each_reviewed_drag_route_is_required_after_a_successful_source_derivation() -> Result<(), String>
{
    let context = semantic::ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let validated = fixture.validated(&context)?;
    let reference = validated.source_reference()?;
    assert_routes(reference);
    let sources = fixture.binding.branch_scopes.validated_source_bytes(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let roles = ReviewedReferenceBindings::derive(
        &fixture.binding.t2,
        &fixture.binding.structured,
        &sources,
    )?;
    let links = drag_links(&roles);
    assert_eq!(links.len(), 3);
    for link in links {
        assert_route_missing(&fixture, &sources, &link)?;
    }
    Ok(())
}

fn drag_links(roles: &ReviewedReferenceBindings) -> Vec<String> {
    roles.entries.iter().flat_map(|row| &row.edges).filter_map(|edge| match &edge.role {
        crate::source_closure::requirement_binding::reference_roles::ReferenceRole::RouteCandidate { candidate_links } if edge.symbol == "TabItem::handle_drag" => Some(candidate_links.clone()),
        _ => None,
    }).flatten().collect()
}

fn assert_route_missing(
    fixture: &OpenFixture,
    sources: &[crate::source_closure::branch_catalog::ValidatedScopeSourceBytes<'_>],
    link: &str,
) -> Result<(), String> {
    let mut changed = fixture.binding.structured.clone();
    let before = changed.candidates.len();
    changed
        .candidates
        .retain(|candidate| candidate.identity_fingerprint != link);
    assert_eq!(changed.candidates.len() + 1, before);
    assert!(ReviewedReferenceBindings::derive(&fixture.binding.t2, &changed, sources).is_err());
    Ok(())
}
