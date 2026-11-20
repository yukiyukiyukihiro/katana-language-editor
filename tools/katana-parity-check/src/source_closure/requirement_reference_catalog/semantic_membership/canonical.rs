#[path = "canonical/admission_witness.rs"]
mod admission_witness;
#[path = "canonical/branch_anchors.rs"]
mod branch_anchors;
#[path = "canonical/capture.rs"]
mod capture;
#[path = "canonical/carry_forward.rs"]
mod carry_forward;
#[path = "canonical/external_facts.rs"]
mod external_facts;
#[path = "canonical/file_graph.rs"]
mod file_graph;
#[path = "canonical/identity.rs"]
mod identity;
#[path = "canonical/model.rs"]
mod model;
#[path = "canonical/projection.rs"]
mod projection;
#[path = "canonical/publication_eligibility.rs"]
mod publication_eligibility;
#[path = "canonical/publication_proof.rs"]
mod publication_proof;
#[path = "canonical/reference_subjects.rs"]
mod reference_subjects;
#[path = "canonical/requirement_anchors.rs"]
mod requirement_anchors;
pub(in crate::source_closure) use reference_subjects::{
    ReferenceCatalogView, ReferenceSubject, reference_catalog_view,
};
#[path = "canonical/retained_action_diagnostics.rs"]
mod retained_action_diagnostics;
#[path = "canonical/reviewed_breadcrumb_source.rs"]
mod reviewed_breadcrumb_source;
#[path = "canonical/reviewed_document_navigation.rs"]
mod reviewed_document_navigation;
#[path = "canonical/reviewed_source_ranges.rs"]
mod reviewed_source_ranges;
#[path = "canonical/reviewed_status_source.rs"]
mod reviewed_status_source;
#[path = "canonical/reviewed_toc_source.rs"]
mod reviewed_toc_source;
#[path = "canonical/role_contract.rs"]
mod role_contract;
#[path = "canonical/search_routes.rs"]
mod search_routes;
#[path = "canonical/typed_facts.rs"]
mod typed_facts;
#[path = "canonical/validation_context.rs"]
mod validation_context;
#[path = "canonical/verified_reexports.rs"]
mod verified_reexports;
#[path = "canonical/workspace_admission.rs"]
mod workspace_admission;

#[cfg(test)]
pub(in crate::source_closure) use capture::ReviewCaptureView;
pub(in crate::source_closure) use capture::{
    CurrentSourceContext, SdkInputs, assemble, capture_raw, validate_embedded, validate_sdk,
};
pub(in crate::source_closure) use model::CanonicalMembershipEvidence;
pub(in crate::source_closure) use publication_eligibility::ValidatedMembership;
pub(in crate::source_closure) use publication_proof::{
    SemanticCollectionProof, SemanticPublicationProof,
};
pub(in crate::source_closure) use retained_action_diagnostics::RetainedActionDiagnosticLink;
pub(in crate::source_closure) use search_routes::{ReviewedSearchRoute, reviewed_search_links};
pub(in crate::source_closure) use validation_context::ValidationContext;

pub(in crate::source_closure) fn validate_view(
    evidence: &CanonicalMembershipEvidence,
) -> Result<(), String> {
    match evidence {
        CanonicalMembershipEvidence::Captured { catalog } => {
            validate_reviewed_source_witness(catalog)?;
            validate_reviewed_dependency_sources(catalog)?;
            identity::same(
                "semantic member view",
                &projection::build(
                    &catalog.references,
                    &catalog.typed_facts,
                    &catalog.role_contract,
                )?,
                &catalog.membership_view,
            )
        }
        CanonicalMembershipEvidence::NotCaptured { reason } if reason.trim().is_empty() => {
            Err("not_captured semantic memberships require a reason".into())
        }
        CanonicalMembershipEvidence::NotCaptured { .. } => Ok(()),
    }
}

fn validate_reviewed_source_witness(
    catalog: &model::CanonicalMembershipCatalog,
) -> Result<(), String> {
    let witness = &catalog.workspace_admissions.capture_witness;
    let reviewed_ui = admission_witness::reviewed_ui_inventory(witness);
    if catalog.typed_facts.replace_route_source_tree_sha256 != reviewed_ui {
        return Err("reviewed Replace inventory differs from the capture witness".into());
    }
    if catalog.typed_facts.dirty_status_source != reviewed_status_source::capture_dirty(witness) {
        return Err("reviewed dirty status source differs from the capture witness".into());
    }
    if catalog.typed_facts.activity_status_source
        != reviewed_status_source::capture_activity(witness, reviewed_ui.is_some())
    {
        return Err("reviewed activity status source differs from the capture witness".into());
    }
    if catalog.typed_facts.toc_scroll_source != reviewed_toc_source::capture(witness) {
        return Err("reviewed TOC scroll source differs from the capture witness".into());
    }
    if catalog.typed_facts.breadcrumb_source != reviewed_breadcrumb_source::capture(witness) {
        return Err("reviewed breadcrumb source differs from the capture witness".into());
    }
    if catalog.typed_facts.document_navigation_source
        != reviewed_document_navigation::capture(witness)
    {
        return Err("reviewed document navigation source differs from the capture witness".into());
    }
    Ok(())
}

fn validate_reviewed_dependency_sources(
    catalog: &model::CanonicalMembershipCatalog,
) -> Result<(), String> {
    let typed = &catalog.typed_facts;
    if let Some(digest) = typed.command_dispatch_source_sha256.as_deref()
        && (typed.replace_route_source_tree_sha256.is_none()
            || digest != crate::source_closure::requirement_diagnostic::COMMAND_SOURCE_SHA256)
    {
        return Err("reviewed command dispatch source differs from the capture witness".into());
    }
    external_facts::validate_cursor_entry(
        &typed.cursor_entry_source,
        catalog.workspace_admissions.external_sources.as_ref(),
        &catalog.workspace_admissions.capture_witness,
    )
}

#[cfg(test)]
#[path = "canonical/tests.rs"]
pub(in crate::source_closure) mod tests;

pub(in crate::source_closure) fn completeness_errors(
    evidence: &CanonicalMembershipEvidence,
) -> Vec<String> {
    publication_eligibility::evidence_errors(evidence)
}

pub(in crate::source_closure) fn validate_original_input(
    evidence: &CanonicalMembershipEvidence,
    source: &crate::source_closure::artifact_model::SourceClosureArtifact,
    input: &crate::source_closure::operational_input::SourceClosureInput,
) -> Result<(), String> {
    let CanonicalMembershipEvidence::Captured { catalog } = evidence else {
        return Err("semantic publication denied: verified_capture_input_unavailable".into());
    };
    admission_witness::validate(
        &catalog.workspace_admissions.capture_witness,
        source,
        Some(input),
        None,
    )
}

#[cfg(test)]
pub(in crate::source_closure) fn observed_baseline_decodes() -> usize {
    validation_context::observed_decodes()
}
