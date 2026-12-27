use super::{
    legacy::{ast::only, model::FixedAstSite},
    model::{CallLink, NodeKind, ProgramNode, SourceProgram},
};
use crate::source_closure::requirement_diagnostic::file_command_route::shortcut_arbitration::tokens;

pub(super) mod placement;
mod rules;

pub(super) fn derive(programs: &[SourceProgram]) -> Result<Vec<CallLink>, String> {
    let mut links = Vec::new();
    for &(from, to, expected, count) in rules::CALLS {
        program(programs, to)?;
        let source = program(programs, from)?;
        let nodes = matching(source, expected, NodeKind::Expression)?;
        if nodes.len() != count {
            return Err(format!("call origin population differs: {from}->{to}"));
        }
        for node in nodes {
            let arguments = source
                .nodes
                .iter()
                .filter(|child| child.parent == Some(node.id) && child.kind == NodeKind::Argument)
                .map(|child| child.site.clone())
                .collect();
            links.push(CallLink {
                from,
                to,
                call: node.site.clone(),
                arguments,
            });
        }
    }
    Ok(links)
}

pub(super) fn program<'a>(
    programs: &'a [SourceProgram],
    id: &str,
) -> Result<&'a SourceProgram, String> {
    only(
        programs.iter().filter(|program| program.id == id).collect(),
        id,
    )
}

pub(super) fn matching<'a>(
    program: &'a SourceProgram,
    expected: &str,
    kind: NodeKind,
) -> Result<Vec<&'a ProgramNode>, String> {
    let expected = tokens(expected)?;
    let mut result = Vec::new();
    for node in &program.nodes {
        if node.kind == kind && tokens(&node.raw)? == expected {
            result.push(node);
        }
    }
    Ok(result)
}

pub(super) fn site(
    programs: &[SourceProgram],
    id: &str,
    expected: &str,
    kind: NodeKind,
) -> Result<FixedAstSite, String> {
    let node = only(matching(program(programs, id)?, expected, kind)?, expected)?;
    Ok(node.site.clone())
}
