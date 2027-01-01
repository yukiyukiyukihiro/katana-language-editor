use super::{
    Qualification, Relation, ValidatedFamilyCd,
    dispatch::{CommandSite, CommandSites, require_binding},
};
use crate::source_closure::{
    artifact_model::BranchRecord, edge_model::ClosureEdge,
    requirement_binding::RequirementBindingResult,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct HandlerScope {
    records: BTreeMap<String, (BranchRecord, ClosureEdge)>,
}

impl HandlerScope {
    pub(super) fn capture(
        checked: &ValidatedFamilyCd,
        branches: &BTreeMap<&str, &BranchRecord>,
        edges: &BTreeMap<&str, &ClosureEdge>,
    ) -> Result<Self, String> {
        let mut targets = BTreeSet::new();
        for site in checked.handler_sites()? {
            if !targets.insert(site.key()) {
                return Err("duplicate reviewed handler site".into());
            }
        }
        let mut records = BTreeMap::new();
        for (&id, &edge) in edges {
            if targets.contains(&(edge.span.as_str(), edge.kind.as_str())) {
                let branch = *branches.get(id).ok_or("missing handler branch")?;
                records.insert(id.to_owned(), (branch.clone(), edge.clone()));
            }
        }
        Ok(Self { records })
    }

    fn claims(
        &self,
        checked: &ValidatedFamilyCd,
        occurrence: &str,
    ) -> Result<CommandSites, String> {
        let mut sites = BTreeMap::new();
        for site in checked.handler_sites()? {
            if sites.insert(site.key(), site).is_some() {
                return Err("ambiguous handler branch role".into());
            }
        }
        let mut claims = BTreeMap::new();
        for (id, (branch, edge)) in &self.records {
            let key = (edge.span.as_str(), edge.kind.as_str());
            let site = sites
                .remove(&key)
                .ok_or("foreign or duplicate handler branch")?;
            if id != &branch.branch_id {
                return Err("handler branch identity differs".into());
            }
            let (proof, outcome) = site.bind(branch, edge)?;
            let qualification = Qualification::ExecutionRequired { proof, outcome };
            claims.insert(
                id.clone(),
                CommandSite {
                    occurrence: occurrence.into(),
                    qualification,
                },
            );
        }
        if let Some((span, kind)) = sites.keys().next() {
            return Err(format!("missing handler branch {kind}: {span}"));
        }
        Ok(claims)
    }

    /* WHY: T2の結合有無は現行の親から決める。未結合行の順序や要件への所属は変更しない。 */
    pub(super) fn project(
        &self,
        checked: &ValidatedFamilyCd,
        t2: &RequirementBindingResult,
        occurrence: &str,
        rows: &mut [Relation],
    ) -> Result<CommandSites, String> {
        let mut claims = self.claims(checked, occurrence)?;
        let mut bound = BTreeSet::new();
        for binding in &t2.bindings {
            if let Some((branch, _)) = self.records.get(&binding.branch_id) {
                require_binding(binding, branch)?;
                bound.insert(&binding.branch_id);
            }
        }
        for row in rows {
            if self.records.contains_key(&row.branch_id) {
                if row.qualification != Qualification::Open || bound.contains(&row.branch_id) {
                    return Err("handler branch has conflicting roles".into());
                }
                let claim = claims
                    .remove(&row.branch_id)
                    .ok_or("duplicate raw handler")?;
                row.qualification = claim.qualification;
                row.occurrence_identity = Some(claim.occurrence);
            }
        }
        if bound.len() != claims.len() {
            return Err("handler branch lacks exact T2 membership".into());
        }
        Ok(claims)
    }
}
