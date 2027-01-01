use super::{
    BranchRecord, ClosureEdge, ExpressionKind, NodeKind, ProgramNode, SourceProgram,
    SyntaxEvidence, legacy, sha256_hex, tokens,
};

pub(super) fn verify_site(
    branch: &BranchRecord,
    edge: &ClosureEdge,
    program: &SourceProgram,
    node: &ProgramNode,
    byte_site: &SyntaxEvidence,
    source_sha256: &str,
) -> Result<(), String> {
    verify_record(branch, edge, node)?;
    if branch.symbol.strip_prefix("impl::") != Some(program.typed_owner.name.as_str())
        || node.site.excerpt_sha256 != sha256_hex(node.raw.as_bytes())
        || node.site.file_sha256 != program.method.file_sha256
        || node.site.file_sha256 != source_sha256
        || node.site.span_domain != "kle.utf8-ast-byte-slice.v1"
        || node.site.bytes != byte_site.span
        || node.raw != byte_site.raw
        || node.site.excerpt_sha256 != byte_site.sha256
        || node.site.resolved_owner != program.method.resolved_owner
        || program.typed_owner.kind != "function_declaration"
        || (edge.kind == "return" && node.expression != Some(ExpressionKind::Return))
    {
        return Err("FileCurrent typed owner/kind/raw/hash differs".into());
    }
    Ok(())
}

fn verify_record(
    branch: &BranchRecord,
    edge: &ClosureEdge,
    node: &ProgramNode,
) -> Result<(), String> {
    if branch.file != node.site.path
        || branch.span.start_line != node.site.start_line
        || branch.span.end_line != node.site.end_line
        || branch.incoming_edges.as_slice() != std::slice::from_ref(&edge.id)
        || branch.symbol != edge.from_symbol
        || edge.from_file != node.site.path
        || branch.kind != edge.kind
        || branch.condition != node.raw.trim()
        || branch.source_excerpt_sha256 != sha256_hex(branch.condition.as_bytes())
    {
        return Err("FileCurrent typed owner/kind/raw/hash differs from branch record".into());
    }
    Ok(())
}

pub(super) fn enclosing_guard<'a>(
    program: &'a SourceProgram,
    node: &'a ProgramNode,
) -> Result<&'a ProgramNode, String> {
    if node.kind == NodeKind::Condition {
        return Ok(node);
    }
    let mut cursor = node;
    while let Some(parent) = cursor.parent {
        if parent >= cursor.id {
            return Err("FileCurrent node parent is not an ancestor".into());
        }
        cursor = program
            .nodes
            .get(parent)
            .ok_or("FileCurrent node parent missing")?;
        if cursor.expression == Some(ExpressionKind::If) {
            return condition(program, cursor.id);
        }
    }
    Err("FileCurrent branch has no exact guard".into())
}

fn condition(program: &SourceProgram, parent: usize) -> Result<&ProgramNode, String> {
    legacy::ast::only(
        program
            .nodes
            .iter()
            .filter(|child| child.parent == Some(parent) && child.kind == NodeKind::Condition)
            .collect(),
        "FileCurrent enclosing guard",
    )
}

pub(super) fn guard_outcome(raw: &str) -> Result<&'static str, String> {
    let actual = tokens(raw)?;
    if actual == tokens("!Self::is_openable_file(app, &path)")? {
        Ok("file_current.invalid_file_requires_input_effect")
    } else if actual == tokens("app.state.workspace.data.is_none()")? {
        Ok("file_current.missing_workspace_requires_input_effect")
    } else {
        Err("FileCurrent guard is outside the reviewed outcomes".into())
    }
}
