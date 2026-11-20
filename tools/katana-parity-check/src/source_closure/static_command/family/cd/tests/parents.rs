use super::super::{
    super::{FamilyContext, FamilySourceBundle},
    derive_embedded, derive_sdk,
};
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
    check(&FamilyContext {
        source: &fixture.source,
        source_bytes: &fixture.source_bytes,
        branches: &fixture.branches,
        branch_bytes: &branch_bytes,
        t2: &fixture.binding.t2,
        t3: &fixture.binding.t3,
        structured: &fixture.binding.structured,
        requirements: REQUIREMENTS.as_bytes(),
        sources: &sources,
    })
}

#[test]
fn same_provided_sdk_and_embedded_capture_all_six_without_promoting_execution() -> Result<(), String>
{
    with_context(|context| {
        let before = raw(context)?;
        let positive = derive_sdk(&sdk()?, context)?;
        let evidence = positive.evidence();
        let bundle = serde_json::from_slice(
            &serde_json::to_vec(&evidence.ab.bundle).map_err(|error| error.to_string())?,
        )
        .map_err(|error| error.to_string())?;
        let embedded = derive_embedded(bundle, context)?;
        assert_eq!(
            serde_json::to_vec(evidence).map_err(|error| error.to_string())?,
            serde_json::to_vec(embedded.evidence()).map_err(|error| error.to_string())?
        );
        assert_eq!(evidence.commands.len(), 6);
        assert_eq!(evidence.programs.len(), 29);
        assert_eq!(evidence.ab.parents.legacy_raw_routes.len(), 4);
        assert!(!evidence.ab.execution_performed && !evidence.ab.profile_authenticated);
        assert!(!evidence.ab.terminal_proof_complete);
        assert_eq!(context.t2.unresolved.len(), 8);
        assert_eq!(context.t2.unbound_branches.len(), 7659);
        assert_eq!(context.structured.candidates.len(), 182);
        assert_eq!(before, raw(context)?);
        Ok(())
    })
}

fn raw(context: &FamilyContext<'_>) -> Result<Vec<u8>, String> {
    serde_json::to_vec(&(context.t2, context.t3, context.structured))
        .map_err(|error| error.to_string())
}

#[test]
fn positive_precedes_missing_family_input_and_foreign_parent_rejection() -> Result<(), String> {
    with_context(|context| {
        let sdk = sdk()?;
        derive_sdk(&sdk, context)?;
        let mut bundle = FamilySourceBundle::capture(&sdk)?;
        bundle.files.pop();
        assert!(derive_embedded(bundle, context).is_err());
        let bundle = FamilySourceBundle::capture(&sdk)?;
        let mut t3 = context.t3.clone();
        t3.fingerprint.push('x');
        assert!(
            derive_embedded(
                bundle,
                &FamilyContext {
                    t3: &t3,
                    ..*context
                }
            )
            .is_err()
        );
        Ok(())
    })
}
