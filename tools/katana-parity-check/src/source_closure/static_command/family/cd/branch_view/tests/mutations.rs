#![cfg(test)]

use super::{super::*, fixture};

pub(super) fn foreign_bytes(checked: &ValidatedFamilyCd) -> Result<SyntaxEvidence, String> {
    let current = super::super::super::links::program(&checked.evidence.programs, PROGRAM)?;
    let foreign = checked
        .evidence
        .programs
        .iter()
        .filter(|program| program.id != PROGRAM)
        .flat_map(|program| &program.nodes)
        .find(|node| {
            node.kind == NodeKind::Then
                && node.site.path != PATH
                && !current.nodes.iter().any(|local| {
                    local.kind == NodeKind::Then && local.site.bytes == node.site.bytes
                })
        })
        .ok_or("genuine foreign Then node missing")?;
    let source = file_source(checked, &foreign.site.path)?;
    fixture::bytes(source, foreign)
}

fn file_source<'a>(checked: &'a ValidatedFamilyCd, path: &str) -> Result<&'a str, String> {
    let file = legacy::ast::only(
        checked
            .evidence
            .ab
            .bundle
            .files
            .iter()
            .filter(|file| file.path == path)
            .collect(),
        "foreign source",
    )?;
    std::str::from_utf8(&file.bytes).map_err(|error| error.to_string())
}

pub(super) fn foreign_guard(
    checked: &mut ValidatedFamilyCd,
    case: &fixture::Case,
) -> Result<(), String> {
    let program = super::super::super::links::program(&checked.evidence.programs, PROGRAM)?;
    let node = program
        .nodes
        .get(case.node)
        .ok_or("genuine Then node missing")?;
    let guard_id = site::enclosing_guard(program, node)?.id;
    let program = legacy::ast::only(
        checked
            .evidence
            .programs
            .iter_mut()
            .filter(|program| program.id == PROGRAM)
            .collect(),
        "mutable FileCurrent program",
    )?;
    let guard = program
        .nodes
        .get_mut(guard_id)
        .ok_or("genuine guard missing")?;
    let original = guard.raw.clone();
    guard.raw = "foreign_guard()".into();
    assert_ne!(guard.raw, original);
    Ok(())
}
