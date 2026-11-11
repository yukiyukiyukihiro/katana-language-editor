use super::{
    model::{Catalog, RULE_REVISION, SCHEMA},
    row_selection, sources,
};
use crate::source_closure::{
    artifact_model::{BranchCatalogArtifact, SourceClosureArtifact},
    branch_catalog::BranchScopeEvidence,
    fingerprint::sha256_hex,
    operational_input::FIXED_KATANA_REVISION,
    source_anchor::model::SourceAnchorCatalog,
    source_requirement_alias_ledger::{ALIAS_LEDGER, REQUIREMENTS, RequirementSourceAliasLedger},
};

pub(super) fn validate(
    references: &Catalog,
    source: &SourceClosureArtifact,
    source_bytes: &[u8],
    branches: &BranchCatalogArtifact,
    scopes: &BranchScopeEvidence,
    anchors: &SourceAnchorCatalog,
    anchor_bytes: &[u8],
) -> Result<(), String> {
    let files = scopes.validated_source_bytes(source, source_bytes, branches)?;
    let index = sources::from_validated_bytes(files)?;
    validate_rows(references, &index)?;
    validate_metadata(references, source_bytes, anchor_bytes)?;
    validate_embedded_root(references, &source.root)?;
    validate_embedded_anchors(anchors, anchor_bytes)?;
    /* WHY: embedded lock の観測を SDK 再認証と称さない。 */
    crate::source_closure::operational_evidence::validate_hash(
        &references.cargo_lock_sha256,
        "embedded reference Cargo.lock",
    )
}

fn validate_rows(references: &Catalog, index: &sources::SourceIndex) -> Result<(), String> {
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?;
    let rows = row_selection::collect(&aliases, index)?;
    if references.rows != rows {
        return Err(
            "embedded reference rows differ from independent ordered reconstruction".into(),
        );
    }
    Ok(())
}

fn validate_metadata(
    references: &Catalog,
    source_bytes: &[u8],
    anchor_bytes: &[u8],
) -> Result<(), String> {
    if references.schema != SCHEMA
        || references.rule_revision != RULE_REVISION
        || !references.diagnostic_only
        || references.execution
        || references.passing
        || references.source_closure_sha256 != sha256_hex(source_bytes)
        || references.source_anchor_sha256 != sha256_hex(anchor_bytes)
        || references.requirements_sha256 != sha256_hex(REQUIREMENTS.as_bytes())
        || references.alias_ledger_sha256 != sha256_hex(ALIAS_LEDGER.as_bytes())
        || references.katana_revision != FIXED_KATANA_REVISION
    {
        return Err("embedded reference metadata differs from checker inputs".into());
    }
    Ok(())
}

fn validate_embedded_root(
    references: &Catalog,
    root: &crate::source_closure::root_model::ManifestRoot,
) -> Result<(), String> {
    crate::source_closure::requirement_binding::RequirementBindingResult::ensure_same_root(
        root,
        &references.root,
    )
}

fn validate_embedded_anchors(
    anchors: &SourceAnchorCatalog,
    anchor_bytes: &[u8],
) -> Result<(), String> {
    if super::generation::canonical(anchors)? != anchor_bytes {
        return Err("embedded anchors are not canonical JSON".into());
    }
    Ok(())
}
