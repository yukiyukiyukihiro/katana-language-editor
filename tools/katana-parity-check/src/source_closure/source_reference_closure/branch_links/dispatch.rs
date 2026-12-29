use super::{Qualification, SourceParents, ValidatedFamilyCd};
use crate::source_closure::{artifact_model::BranchRecord, edge_model::ClosureEdge};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct DispatchScope {
    sites: BTreeMap<String, (BranchRecord, ClosureEdge)>,
}

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize)]
pub(super) struct CommandSite {
    pub(super) occurrence: String,
    pub(super) qualification: Qualification,
}

pub(super) type CommandSites = BTreeMap<String, CommandSite>;

impl DispatchScope {
    pub(super) fn capture(
        checked: &ValidatedFamilyCd,
        parents: &SourceParents<'_>,
        branches: &BTreeMap<&str, &BranchRecord>,
        edges: &BTreeMap<&str, &ClosureEdge>,
    ) -> Result<Self, String> {
        let targets = checked
            .dispatch_sites()?
            .map(|site| site.locator())
            .collect::<BTreeSet<_>>();
        let mut sites = BTreeMap::new();
        for (&id, &edge) in edges {
            if !matches!(edge.kind.as_str(), "match" | "match_body")
                || !targets.contains(edge.span.as_str())
            {
                continue;
            }
            let branch = *branches
                .get(id)
                .ok_or("dispatch branch missing from catalog")?;
            let record = (branch.clone(), edge.clone());
            if sites.insert(edge.span.clone(), record).is_some() {
                return Err("duplicate dispatch branch scope".into());
            }
        }
        require_bound(parents, sites.values().map(|(branch, _)| branch))?;
        Ok(Self { sites })
    }

    pub(super) fn project(
        &self,
        checked: &ValidatedFamilyCd,
        occurrence: &str,
    ) -> Result<CommandSites, String> {
        let mut rows = BTreeMap::new();
        for site in checked.dispatch_sites()? {
            let (branch, edge) = self
                .sites
                .get(site.locator())
                .ok_or_else(|| format!("missing dispatch scope: {}", site.locator()))?;
            let (proof, outcome) = site.bind(branch, edge)?;
            let row = CommandSite {
                occurrence: occurrence.into(),
                qualification: Qualification::ExecutionRequired { proof, outcome },
            };
            if rows.insert(branch.branch_id.clone(), row).is_some() {
                return Err("duplicate dispatch branch identity".into());
            }
        }
        if rows.len() != self.sites.len() {
            return Err("foreign dispatch branch scope".into());
        }
        Ok(rows)
    }

    pub(super) fn require(
        &self,
        checked: &ValidatedFamilyCd,
        occurrence: &str,
        claims: &CommandSites,
    ) -> Result<(), String> {
        if *claims != self.project(checked, occurrence)? {
            return Err("dispatch claims differ from verified command occurrence".into());
        }
        Ok(())
    }
}

/* WHY: 固定原本の両dispatchは別要件のファイル参照で既結合。実行義務はrawとは別に保持する。 */
fn require_bound<'a>(
    parents: &SourceParents<'_>,
    branches: impl Iterator<Item = &'a BranchRecord>,
) -> Result<(), String> {
    let expected = branches
        .map(|branch| (branch.branch_id.as_str(), branch))
        .collect::<BTreeMap<_, _>>();
    let mut bound = BTreeSet::new();
    if parents
        .t2
        .unbound_branches
        .iter()
        .any(|row| expected.contains_key(row.branch_id.as_str()))
    {
        return Err("dispatch branch present in raw unbound".into());
    }
    for row in &parents.t2.bindings {
        let Some(branch) = expected.get(row.branch_id.as_str()) else {
            continue;
        };
        require_binding(row, branch)?;
        bound.insert(&row.branch_id);
    }
    if expected.len() != bound.len() {
        return Err("dispatch branch missing T2 binding".into());
    }
    Ok(())
}

pub(super) fn require_binding(
    row: &crate::source_closure::requirement_binding::RequirementBinding,
    branch: &BranchRecord,
) -> Result<(), String> {
    if row.source_path != branch.file
        || row.span_start_line != branch.span.start_line
        || row.span_end_line != branch.span.end_line
        || row.source_excerpt_sha256 != branch.source_excerpt_sha256
    {
        return Err("command branch differs from its T2 binding".into());
    }
    Ok(())
}
