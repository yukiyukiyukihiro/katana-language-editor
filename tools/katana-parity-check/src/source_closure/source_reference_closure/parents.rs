use std::collections::BTreeMap;

use super::{InvalidEvidence, SourceParents};
use crate::source_closure::{
    requirement_binding::{
        RequirementBindingResult, RequirementBindingUnresolved, reference_roles::ReferenceKey,
    },
    requirement_source_inventory::RequirementSourceInventoryReport,
    source_requirement_alias_ledger::{REQUIREMENTS, RequirementSourceAliasLedger},
    structured_leaf_candidates::StructuredLeafCandidatesReport,
};

pub(super) fn verify(p: &SourceParents<'_>) -> Result<(), InvalidEvidence> {
    if p.source.publication_bytes()? != p.source_bytes {
        return Err(InvalidEvidence::Parent(
            "source publication identity mismatch".into(),
        ));
    }
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?;
    let inventory =
        RequirementSourceInventoryReport::build(REQUIREMENTS.as_bytes(), p.source, &aliases)?;
    same("inventory", &inventory, p.inventory)?;
    let t2 = RequirementBindingResult::build(&inventory.entries(), p.source, p.branches)?;
    same("T2 requirement binding", &t2, p.t2)?;
    verify_t3(p)?;
    let structured = StructuredLeafCandidatesReport::build(p.source, p.branches, p.t2, p.t3)?;
    same("structured leaf candidates", &structured, p.structured)?;
    if keyed(&p.t2.unresolved)? != keyed(&p.structured.requirement_unresolved)? {
        return Err(InvalidEvidence::Parent(
            "structured raw reference copy differs".into(),
        ));
    }
    Ok(())
}

fn verify_t3(p: &SourceParents<'_>) -> Result<(), InvalidEvidence> {
    p.t2.validate_fingerprint()?;
    RequirementBindingResult::ensure_same_root(&p.source.root, &p.t3.root)?;
    if p.t3.requirement_binding_fingerprint != p.t2.fingerprint {
        return Err(InvalidEvidence::Parent(
            "T3 requirement binding parent fingerprint mismatch".into(),
        ));
    }
    p.t3.validate_fingerprint()?;
    p.t3.validate_branch_span_precision()?;
    Ok(())
}

fn keyed(
    rows: &[RequirementBindingUnresolved],
) -> Result<BTreeMap<ReferenceKey, String>, InvalidEvidence> {
    let mut result = BTreeMap::new();
    for row in rows {
        let key = ReferenceKey {
            requirement_id: row.requirement_id.clone(),
            short_reference: row.short_reference.clone(),
            source_path: row.source_path.clone(),
        };
        if result.insert(key, row.reason.clone()).is_some() {
            return Err(InvalidEvidence::Parent(
                "duplicate raw reference key".into(),
            ));
        }
    }
    Ok(result)
}

fn same<T: serde::Serialize>(label: &str, expected: &T, stored: &T) -> Result<(), InvalidEvidence> {
    if super::hash(expected)? != super::hash(stored)? {
        return Err(InvalidEvidence::Parent(format!(
            "{label} differs from canonical reconstruction"
        )));
    }
    Ok(())
}
