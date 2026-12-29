use super::{
    ValidatedFamilyCd,
    legacy::ast::only,
    model::{ExpressionKind as Expr, NodeKind as Node, ProgramNode, SourceProgram},
    specs,
};
use crate::source_closure::{
    artifact_model::BranchRecord, edge_model::ClosureEdge, fingerprint::sha256_hex,
};

mod rules;
mod session;

pub(in crate::source_closure) struct HandlerSite<'a> {
    family: &'a str,
    program: &'a SourceProgram,
    node: &'a ProgramNode,
    owner: String,
    kind: &'static str,
    role: &'static str,
}

impl ValidatedFamilyCd {
    pub(in crate::source_closure) fn handler_sites(&self) -> Result<Vec<HandlerSite<'_>>, String> {
        let mut sites = Vec::new();
        for &(id, rules) in rules::COMMANDS.iter().chain(session::SESSION) {
            let programs = self.evidence.programs.iter().filter(|p| p.id == id);
            let program = only(programs.collect(), id)?;
            let spec = specs::find(id)?;
            if program.method.path != spec.path
                || program.method.resolved_owner != spec.resolved_owner()?
            {
                return Err(format!("handler owner differs: {id}"));
            }
            let symbol = if spec.owner.is_empty() {
                spec.method.to_owned()
            } else {
                format!("impl::{}", spec.method)
            };
            for rule in rules {
                sites.push(HandlerSite {
                    family: &self.evidence.identity,
                    program,
                    node: select(program, rule)?,
                    owner: symbol.clone(),
                    kind: rule.1,
                    role: rule.2,
                });
            }
        }
        Ok(sites)
    }
}

fn select<'a>(program: &'a SourceProgram, rule: &rules::Rule) -> Result<&'a ProgramNode, String> {
    let (bytes, kind, role) = rule;
    let method = &program.method;
    let nodes = program.nodes.iter().filter(|node| {
        let site = &node.site;
        site.bytes.start == bytes.start
            && site.bytes.end == bytes.end
            && site.path == method.path
            && site.file_sha256 == method.file_sha256
            && site.resolved_owner == method.resolved_owner
            && site.bytes.start >= method.bytes.start
            && site.bytes.end <= method.bytes.end
            && node
                .parent
                .and_then(|i| program.nodes.get(i))
                .is_some_and(|parent| matches_role(node, parent, kind))
    });
    only(nodes.collect(), &format!("{}.{}.{kind}", program.id, role))
}

fn matches_role(node: &ProgramNode, parent: &ProgramNode, kind: &str) -> bool {
    let pair = (node.kind, parent.kind);
    match kind {
        "if" => node.kind == Node::Condition && parent.expression == Some(Expr::If),
        "if_then" => node.kind == Node::Then && parent.expression == Some(Expr::If),
        "if_else" => node.kind == Node::Else && parent.expression == Some(Expr::If),
        "match" => pair == (Node::Pattern, Node::MatchArm),
        "match_body" => pair == (Node::Expression, Node::MatchArm),
        "let_else" => pair == (Node::Pattern, Node::Statement),
        "let_else_body" => pair == (Node::Else, Node::Statement),
        "for" => node.kind == Node::Expression && parent.expression == Some(Expr::For),
        "for_body" => node.kind == Node::Block && parent.expression == Some(Expr::For),
        "while" => node.kind == Node::Expression && parent.expression == Some(Expr::While),
        "while_body" => node.kind == Node::Block && parent.expression == Some(Expr::While),
        "return" => node.expression == Some(Expr::Return),
        "break" | "logical_and" => node.expression == Some(Expr::Value),
        _ => false,
    }
}

impl<'a> HandlerSite<'a> {
    pub(in crate::source_closure) fn key(&self) -> (&'a str, &'static str) {
        (&self.node.locator, self.kind)
    }

    fn require_source(&self, branch: &BranchRecord, edge: &ClosureEdge) -> Result<(), String> {
        let site = &self.node.site;
        if (edge.span.as_str(), edge.kind.as_str()) != self.key()
            || edge.from_file != site.path
            || edge.from_symbol != self.owner
            || branch.file != site.path
            || branch.symbol != self.owner
            || branch.span.start_line != site.start_line
            || branch.span.end_line != site.end_line
            || branch.kind != edge.kind
            || branch.incoming_edges.as_slice() != std::slice::from_ref(&edge.id)
            || branch.source_excerpt_sha256 != site.excerpt_sha256
            || branch.source_excerpt_sha256 != sha256_hex(branch.condition.as_bytes())
            || branch.condition != self.node.raw
        {
            return Err(format!(
                "handler branch differs: {} {}",
                self.program.id, edge.span
            ));
        }
        Ok(())
    }

    pub(in crate::source_closure) fn bind(
        &self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
    ) -> Result<(String, String), String> {
        self.require_source(branch, edge)?;
        let outcome = format!(
            "handler.{}.{}.{}.requires_input_effect",
            self.program.id, self.role, self.kind
        );
        let proof = super::super::identity::digest(&(
            self.family,
            &outcome,
            &self.program.method,
            self.node,
            branch,
            edge,
        ))?;
        Ok((proof, outcome))
    }
}
