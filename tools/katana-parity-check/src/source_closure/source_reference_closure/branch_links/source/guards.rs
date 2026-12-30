use super::{BranchInput, InvalidEvidence, SourceParents, hash};
use std::collections::BTreeMap;

pub(super) struct TestGuards {
    sites: BTreeMap<String, (String, String)>,
}

impl TestGuards {
    pub(super) fn capture(
        parents: &SourceParents<'_>,
        inputs: &[BranchInput],
    ) -> Result<Self, InvalidEvidence> {
        parents.scope_view.require_inputs(
            parents.scopes,
            parents.source,
            parents.source_bytes,
            parents.branches,
        )?;
        let mut sites = BTreeMap::new();
        /* WHY: 検証済みの属性位置だけを採用し、配下の処理には資格を継承しない。 */
        for (id, edge) in parents.scope_view.branch_sites() {
            if edge.kind == "cfg" && edge.to_symbol.as_deref() == Some("test") {
                sites.insert(id, edge);
            }
        }
        let files: BTreeMap<_, _> = parents
            .scope_view
            .source_bytes()
            .into_iter()
            .map(|(path, sha, _)| (path, sha))
            .collect();
        Self::bind(inputs, &sites, &files)
    }

    fn bind(
        inputs: &[BranchInput],
        sites: &BTreeMap<&str, &super::ClosureEdge>,
        files: &BTreeMap<&str, &str>,
    ) -> Result<Self, InvalidEvidence> {
        let mut guards = BTreeMap::new();
        for input in inputs {
            let Some(edge) = sites.get(input.branch.branch_id.as_str()) else {
                continue;
            };
            let source = files
                .get(edge.from_file.as_str())
                .ok_or_else(|| "test guard has no validated source".to_owned())?;
            if hash(edge)? != hash(&input.edge)? {
                return Err("test guard edge differs from source".to_owned().into());
            }
            let identity = key(input)?;
            let proof = hash(&("cfg-test-attribute-v1", source, &identity))?;
            let id = input.branch.branch_id.clone();
            if guards.insert(id, (identity, proof)).is_some() {
                return Err("duplicate test guard identity".to_owned().into());
            }
        }
        Ok(Self { sites: guards })
    }

    pub(super) fn proof(&self, input: &BranchInput) -> Result<Option<&str>, InvalidEvidence> {
        if input.branch.kind != "cfg" || input.branch.condition != "test" {
            return Ok(None);
        }
        if let Some((identity, proof)) = self.sites.get(&input.branch.branch_id)
            && *identity == key(input)?
        {
            return Ok(Some(proof));
        }
        Err("test guard differs from authenticated source site"
            .to_owned()
            .into())
    }
}

fn key(input: &BranchInput) -> Result<String, InvalidEvidence> {
    hash(&(input.ordinal, &input.raw, &input.branch, &input.edge))
}
