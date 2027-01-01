use super::{
    BranchRecord, ClosureEdge, NodeKind, PATH, PROGRAM, ProgramNode, SYMBOL, SourceProgram,
    SyntaxEvidence, ValidatedFamilyCd, branch_kind, identity, site,
};
use std::collections::BTreeMap;

type NodeIndex<'a> = BTreeMap<(&'static str, usize, usize), &'a ProgramNode>;

pub(in crate::source_closure) struct FileCurrentView<'a> {
    program: &'a SourceProgram,
    nodes: NodeIndex<'a>,
    pub(super) chain: String,
    program_identity: String,
}

impl<'a> FileCurrentView<'a> {
    pub(super) fn new(checked: &'a ValidatedFamilyCd) -> Result<Self, String> {
        let program = super::super::links::program(&checked.evidence.programs, PROGRAM)?;
        let chain = checked.file_current_chain_identity()?;
        let nodes = node_index(program)?;
        Ok(Self {
            program,
            nodes,
            chain,
            program_identity: identity::digest(program)?,
        })
    }

    pub(in crate::source_closure) fn identity(
        &self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        byte_site: Option<&SyntaxEvidence>,
        source_sha256: &str,
    ) -> Result<Option<(String, String)>, String> {
        if edge.from_file != PATH || edge.from_symbol != SYMBOL {
            return Ok(None);
        }
        let Some(kind) = branch_key(&edge.kind) else {
            return Ok(None);
        };
        let byte_site = byte_site.ok_or("FileCurrent original AST byte site missing")?;
        let key = (kind, byte_site.span.start, byte_site.span.end);
        let node = self
            .nodes
            .get(&key)
            .ok_or("FileCurrent branch node missing")?;
        site::verify_site(branch, edge, self.program, node, byte_site, source_sha256)?;
        let guard = site::enclosing_guard(self.program, node)?;
        let outcome = site::guard_outcome(&guard.raw)?;
        /* WHY: 全programの純digestだけを同投影内で共有し、各node/guard照合は毎回実行する。 */
        let proof = identity::digest(&(&self.chain, &self.program_identity, node, guard, outcome))?;
        Ok(Some((proof, outcome.into())))
    }
}

fn branch_key(kind: &str) -> Option<&'static str> {
    match branch_kind(kind)? {
        NodeKind::Condition => Some("if"),
        NodeKind::Then => Some("if_then"),
        NodeKind::Expression => Some("return"),
        _ => None,
    }
}

fn node_index(program: &SourceProgram) -> Result<NodeIndex<'_>, String> {
    let mut nodes = BTreeMap::new();
    for node in &program.nodes {
        let kind = match node.kind {
            NodeKind::Condition => "if",
            NodeKind::Then => "if_then",
            NodeKind::Expression => "return",
            _ => continue,
        };
        let key = (kind, node.site.bytes.start, node.site.bytes.end);
        if nodes.insert(key, node).is_some() {
            return Err("FileCurrent branch node is not unique".into());
        }
    }
    Ok(nodes)
}
