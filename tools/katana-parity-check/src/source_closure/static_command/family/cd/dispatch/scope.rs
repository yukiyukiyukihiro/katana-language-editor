use super::super::{
    ValidatedFamilyCd,
    legacy::{ast::Ast, model::FixedAstSite},
};
use crate::source_closure::{
    artifact_model::BranchRecord, ast_resolution::span_to_text, edge_model::ClosureEdge,
    fingerprint::sha256_hex,
};
use syn::spanned::Spanned as _;

/* WHY: 登録は識別子、分岐はパターン全体を指す。同じ検証済みarmで両者を結ぶ。 */
pub(in crate::source_closure) struct DispatchSite {
    command: &'static str,
    locator: String,
    site: FixedAstSite,
}

pub(super) fn capture(
    ast: &Ast<'_>,
    dispatch: &FixedAstSite,
    arm: &syn::Arm,
    method: &'static str,
    command: &'static str,
) -> Result<[DispatchSite; 2], String> {
    let capture = |span, kind| -> Result<DispatchSite, String> {
        let site = ast.site(span, method, kind)?;
        if site.path != dispatch.path
            || site.file_sha256 != dispatch.file_sha256
            || site.bytes.start < dispatch.bytes.start
            || site.bytes.end > dispatch.bytes.end
        {
            return Err(format!("dispatch branch outside verified arm: {command}"));
        }
        Ok(DispatchSite {
            command,
            locator: span_to_text(&site.path, &span),
            site,
        })
    };
    Ok([
        capture(arm.pat.span(), "match")?,
        capture(arm.body.span(), "match_body")?,
    ])
}

pub(in crate::source_closure) struct DispatchOrigin<'a> {
    syntax: &'a DispatchSite,
    family: &'a str,
}

fn require_pair(
    pair: &[DispatchSite; 2],
    command: &super::super::model::CommandProgram,
) -> Result<(), String> {
    let [pattern, body] = pair;
    if pattern.command != command.registration.id
        || body.command != pattern.command
        || pattern.site.node_kind != "match"
        || body.site.node_kind != "match_body"
        || pattern.site.file_sha256 != command.dispatch.file_sha256
        || body.site.file_sha256 != command.dispatch.file_sha256
        || pattern.site.path != command.dispatch.path
        || body.site.path != command.dispatch.path
        || pattern.site.bytes.start < command.dispatch.bytes.start
        || body.site.bytes.end > command.dispatch.bytes.end
        || pattern.site.bytes.start > command.pattern.bytes.start
        || pattern.site.bytes.end < command.pattern.bytes.end
        || pattern.site.bytes.end > body.site.bytes.start
    {
        return Err("dispatch pattern/body identity differs".into());
    }
    Ok(())
}

impl ValidatedFamilyCd {
    pub(in crate::source_closure) fn dispatch_sites(
        &self,
    ) -> Result<impl Iterator<Item = DispatchOrigin<'_>>, String> {
        let evidence = &self.evidence;
        super::routes::require(&evidence.commands, &evidence.programs, &evidence.links)?;
        if self.dispatch_sites.len() != evidence.commands.len() {
            return Err("dispatch scope population differs".into());
        }
        for (pair, command) in self.dispatch_sites.iter().zip(&evidence.commands) {
            require_pair(pair, command)?;
        }
        super::workspace::require(evidence, &self.workspace_sites)?;
        Ok(self
            .dispatch_sites
            .iter()
            .chain(&self.workspace_sites)
            .flatten()
            .map(|syntax| DispatchOrigin {
                syntax,
                family: &evidence.identity,
            }))
    }
}

impl DispatchSite {
    pub(super) fn matches_node(&self, outcome: &str, kind: &str, node: &FixedAstSite) -> bool {
        self.command == outcome
            && self.site.node_kind == kind
            && self.site.path == node.path
            && self.site.file_sha256 == node.file_sha256
            && self.site.bytes == node.bytes
            && self.site.excerpt_sha256 == node.excerpt_sha256
    }

    fn require_branch(&self, branch: &BranchRecord, edge: &ClosureEdge) -> Result<(), String> {
        let owner = format!("impl::{}", self.site.resolved_owner);
        if edge.span != self.locator
            || edge.from_file != self.site.path
            || edge.from_symbol != owner
            || edge.kind != self.site.node_kind
            || branch.file != self.site.path
            || branch.symbol != owner
            || branch.span.start_line != self.site.start_line
            || branch.span.end_line != self.site.end_line
            || branch.kind != edge.kind
            || branch.incoming_edges.as_slice() != std::slice::from_ref(&edge.id)
            || branch.source_excerpt_sha256 != self.site.excerpt_sha256
            || branch.source_excerpt_sha256 != sha256_hex(branch.condition.as_bytes())
        {
            return Err(format!(
                "dispatch branch identity differs: {} {}",
                self.command, self.locator
            ));
        }
        Ok(())
    }
}

impl<'a> DispatchOrigin<'a> {
    pub(in crate::source_closure) fn locator(&self) -> &'a str {
        &self.syntax.locator
    }

    pub(in crate::source_closure) fn bind(
        &self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
    ) -> Result<(String, String), String> {
        let syntax = self.syntax;
        syntax.require_branch(branch, edge)?;
        let proof = super::super::super::identity::digest(&(
            self.family,
            syntax.command,
            &syntax.site,
            branch,
            edge,
        ))?;
        Ok((
            proof,
            format!("{}.{}.requires_input_effect", syntax.command, edge.kind),
        ))
    }
}
