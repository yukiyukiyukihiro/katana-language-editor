use super::{Relation, dispatch::CommandSites};
use crate::source_closure::{
    canonical_leaf_binding::CanonicalLeafBindingEvidence,
    source_reference_closure::{ParentIdentity, ValidatedReferenceClosure},
};
use std::collections::BTreeSet;

/* WHY: 診断は検証済みの分岐から一方向に導出し、公開用の証跡として再入力させない。 */
#[derive(serde::Serialize)]
pub(in crate::source_closure) struct BranchInspection {
    parents: ParentIdentity,
    unbound: Vec<Relation>,
    bound_commands: CommandSites,
    bound_handlers: CommandSites,
}

impl ValidatedReferenceClosure {
    pub(in crate::source_closure) fn inspect_branches(
        &self,
        binding: &CanonicalLeafBindingEvidence,
    ) -> Result<BranchInspection, String> {
        self.require_sdk()?;
        self.require_branch_relations(binding)?;
        let links = &self.branch_links;
        let mut seen = BTreeSet::new();
        for row in &links.rows {
            if !seen.insert(&row.branch_id) {
                return Err("duplicate unbound branch in inspection".into());
            }
        }
        if binding.t2.unbound_branches != binding.structured.unbound_branches {
            return Err("inspection raw and structured branches differ".into());
        }
        Ok(BranchInspection {
            parents: self.value.parents.clone(),
            unbound: links.rows.clone(),
            bound_commands: links.command_sites.clone(),
            bound_handlers: links.bound_handlers.clone(),
        })
    }
}
