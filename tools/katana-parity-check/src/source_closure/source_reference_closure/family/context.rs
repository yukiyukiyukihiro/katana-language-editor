use super::super::{SourceParents, canonical_bytes};
use crate::source_closure::{
    source_requirement_alias_ledger::REQUIREMENTS, static_command::FamilyContext,
};

pub(super) fn with_context<T>(
    parents: &SourceParents<'_>,
    check: impl FnOnce(&FamilyContext<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let branch_bytes = canonical_bytes(parents.branches).map_err(|e| e.to_string())?;
    check(&FamilyContext {
        source: parents.source,
        source_bytes: parents.source_bytes,
        branches: parents.branches,
        branch_bytes: &branch_bytes,
        t2: parents.t2,
        t3: parents.t3,
        structured: parents.structured,
        requirements: REQUIREMENTS.as_bytes(),
        sources: parents.sources,
    })
}
