use super::{
    BranchRecord, ClosureEdge, PATH, ProgramNode, SourceProgram, SyntaxEvidence, identity, site,
};
use std::collections::BTreeMap;

struct Target<'a> {
    kind: &'static str,
    seen: bool,
    program: &'a SourceProgram,
    node: &'a ProgramNode,
    parent: &'a ProgramNode,
    outcome: &'static str,
}

pub(super) struct Targets<'a> {
    chain: String,
    family: &'static str,
    sites: BTreeMap<(usize, usize), Target<'a>>,
}

impl<'a> Targets<'a> {
    pub(super) fn new(family: &'static str, chain: String) -> Self {
        Self {
            chain,
            family,
            sites: BTreeMap::new(),
        }
    }

    pub(super) fn add(
        &mut self,
        kind: &'static str,
        program: &'a SourceProgram,
        node: &'a ProgramNode,
        parent: &'a ProgramNode,
        outcome: &'static str,
    ) -> Result<(), String> {
        let key = (node.site.bytes.start, node.site.bytes.end);
        let target = Target {
            kind,
            seen: false,
            program,
            node,
            parent,
            outcome,
        };
        if self.sites.insert(key, target).is_some() {
            return Err("duplicate file branch".into());
        }
        Ok(())
    }

    pub(super) fn take(
        &mut self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        bytes: Option<&SyntaxEvidence>,
        source_sha256: &str,
    ) -> Result<Option<(String, String)>, String> {
        /* WHY: 同じ空の本体でも別のarmは別操作。本文ではなく原本のbyte位置で先に限定する。 */
        let Some(bytes) = bytes.filter(|_| edge.from_file == PATH) else {
            return Ok(None);
        };
        let key = (bytes.span.start, bytes.span.end);
        let Some(target) = self.sites.get_mut(&key) else {
            return Ok(None);
        };
        target
            .bind(&self.chain, branch, edge, bytes, source_sha256)
            .map(|proof| {
                Some((
                    proof,
                    format!("{}.{}.requires_input_effect", self.family, target.outcome),
                ))
            })
    }

    pub(super) fn finish(self) -> Result<(), String> {
        if let Some(missing) = self.sites.values().find(|site| !site.seen) {
            return Err(format!(
                "missing raw {} branch: {}:{}",
                self.family, missing.outcome, missing.node.site.start_line
            ));
        }
        Ok(())
    }
}

impl Target<'_> {
    fn bind(
        &mut self,
        chain: &str,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        bytes: &SyntaxEvidence,
        source_sha256: &str,
    ) -> Result<String, String> {
        if self.seen || edge.kind != self.kind {
            return Err("duplicate or mismatched file branch role".into());
        }
        site::verify_site(branch, edge, self.program, self.node, bytes, source_sha256)?;
        let proof = identity::digest(&(chain, self.parent, self.node, self.outcome, branch, edge))?;
        self.seen = true;
        Ok(proof)
    }
}
