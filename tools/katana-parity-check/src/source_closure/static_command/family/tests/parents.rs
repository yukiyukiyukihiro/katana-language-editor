use super::super::{FamilyContext, derive_embedded, derive_sdk, inputs::FamilySourceBundle};
use super::support::sdk;
use crate::source_closure::{
    requirement_reference_catalog::semantic_membership::canonical::{
        ValidationContext, tests::OpenFixture,
    },
    source_requirement_alias_ledger::REQUIREMENTS,
};

fn with_context(
    check: impl FnOnce(&FamilyContext<'_>) -> Result<(), String>,
) -> Result<(), String> {
    let validation = ValidationContext::new()?;
    let fixture = OpenFixture::load(&validation)?;
    let branch_bytes = serde_json::to_vec(&fixture.branches).map_err(|error| error.to_string())?;
    let sources = fixture.binding.branch_scopes.validated_source_bytes(
        &fixture.source,
        &fixture.source_bytes,
        &fixture.branches,
    )?;
    let context = FamilyContext {
        source: &fixture.source,
        source_bytes: &fixture.source_bytes,
        branches: &fixture.branches,
        branch_bytes: &branch_bytes,
        t2: &fixture.binding.t2,
        t3: &fixture.binding.t3,
        structured: &fixture.binding.structured,
        requirements: REQUIREMENTS.as_bytes(),
        sources: &sources,
    };
    check(&context)
}

#[test]
fn sdk_and_embedded_ab_positive_preserve_raw_parents_and_remain_incomplete() -> Result<(), String> {
    with_context(|context| {
        let before = parent_bytes(context)?;
        let verified = derive_sdk(&sdk()?, context)?;
        let evidence = verified.evidence();
        let bundle = serde_json::from_value(
            serde_json::to_value(&evidence.bundle).map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        let embedded = derive_embedded(bundle, context)?;
        assert_eq!(
            serde_json::to_vec(evidence).map_err(|e| e.to_string())?,
            serde_json::to_vec(embedded.evidence()).map_err(|e| e.to_string())?
        );
        assert!(!evidence.execution_performed && !evidence.profile_authenticated);
        assert!(!evidence.terminal_proof_complete);
        assert_eq!(evidence.schema, "kle.file-command-family-ab-source.v1");
        assert_eq!(evidence.commands.len(), 6);
        assert_eq!(evidence.parents.legacy_raw_routes.len(), 4);
        assert_eq!(before, parent_bytes(context)?);
        assert_legacy_populations(context)
    })
}

fn parent_bytes(context: &FamilyContext<'_>) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&(context.t2, context.t3, context.structured))
        .map_err(|error| error.to_string())
}

fn assert_legacy_populations(context: &FamilyContext<'_>) -> Result<(), String> {
    use crate::source_closure::requirement_diagnostic as diagnostic;
    assert_eq!(context.t2.unresolved.len(), 8);
    assert_eq!(context.t2.unbound_branches.len(), 7659);
    assert_eq!(context.structured.candidates.len(), 182);
    let mut tab = diagnostic::reviewed_popup_candidates(context.structured, context.sources)?;
    tab.extend(diagnostic::reviewed_tab_menu_candidates(
        context.structured,
        context.sources,
    )?);
    tab.extend(diagnostic::reviewed_tab_activation_candidates(
        context.structured,
        context.sources,
    )?);
    tab.extend(diagnostic::reviewed_tab_drag_candidates(
        context.structured,
        context.sources,
    )?);
    assert_eq!(tab.len(), 22);
    assert_eq!(context.structured.candidates.len() - tab.len(), 160);
    Ok(())
}

#[test]
fn final_bytes_requirements_and_parent_fingerprint_mutations_are_rejected() -> Result<(), String> {
    with_context(|context| {
        let wire = serde_json::to_vec(&FamilySourceBundle::capture(&sdk()?)?)
            .map_err(|error| error.to_string())?;
        let bad = [
            FamilyContext {
                source_bytes: b"{}",
                ..*context
            },
            FamilyContext {
                branch_bytes: b"{}",
                ..*context
            },
            FamilyContext {
                requirements: b"foreign",
                ..*context
            },
        ];
        reject_contexts(&bad, &wire)?;
        reject_fingerprints(context, &wire)
    })
}

fn reject_fingerprints(context: &FamilyContext<'_>, wire: &[u8]) -> Result<(), String> {
    let mut foreign_t2 = context.t2.clone();
    foreign_t2.fingerprint.push('x');
    let mut foreign_t3 = context.t3.clone();
    foreign_t3.fingerprint.push('x');
    let mut foreign_structured = context.structured.clone();
    foreign_structured.fingerprint.push('x');
    let bad = [
        FamilyContext {
            t2: &foreign_t2,
            ..*context
        },
        FamilyContext {
            t3: &foreign_t3,
            ..*context
        },
        FamilyContext {
            structured: &foreign_structured,
            ..*context
        },
    ];
    reject_contexts(&bad, wire)
}

fn reject_contexts(contexts: &[FamilyContext<'_>], wire: &[u8]) -> Result<(), String> {
    for changed in contexts {
        let bundle = serde_json::from_slice(wire).map_err(|error| error.to_string())?;
        assert!(derive_embedded(bundle, changed).is_err());
    }
    Ok(())
}
