use super::super::{
    legacy::{ast::only, model::FixedAstSite},
    model::{CallLink, ExpressionKind, NodeKind, ProgramNode, SourceProgram},
};

pub(in super::super) fn contains(outer: &FixedAstSite, inner: &FixedAstSite) -> bool {
    outer.span_domain == "kle.utf8-ast-byte-slice.v1"
        && inner.span_domain == outer.span_domain
        && outer.path == inner.path
        && outer.file_sha256 == inner.file_sha256
        && outer.bytes.start < inner.bytes.start
        && inner.bytes.start < inner.bytes.end
        && inner.bytes.end <= outer.bytes.end
}

fn dispatch_arm<'a>(
    source: &'a SourceProgram,
    arm: &FixedAstSite,
) -> Result<&'a ProgramNode, String> {
    only(
        source
            .nodes
            .iter()
            .filter(|node| {
                node.kind == NodeKind::MatchArm
                    && node.site.path == arm.path
                    && node.site.file_sha256 == arm.file_sha256
                    && node.site.bytes == arm.bytes
                    && node.site.excerpt_sha256 == arm.excerpt_sha256
                    && node.site.resolved_owner == source.method.resolved_owner
            })
            .collect(),
        "dispatch match arm",
    )
}

pub(in super::super) fn in_arm(
    source: &SourceProgram,
    arm: &FixedAstSite,
    target: &str,
    links: &[CallLink],
    kind: ExpressionKind,
) -> Result<(), String> {
    let dispatch = dispatch_arm(source, arm)?;
    /* WHY: CloseDocument と CloseActiveDocument で同じ本文が現れるため、arm 内で一意にする。 */
    let link = only(
        links
            .iter()
            .filter(|link| link.from == source.id && link.to == target && contains(arm, &link.call))
            .collect(),
        "dispatch arm call",
    )?;
    let call = call_node(source, link, kind)?;
    if !std::ptr::eq(ancestor(source, call, NodeKind::MatchArm)?, dispatch) {
        return Err("dispatch call belongs to another arm".into());
    }
    Ok(())
}

pub(in super::super) fn dialog_child<'a>(
    program: &'a SourceProgram,
    parent: &ProgramNode,
    role: NodeKind,
) -> Result<&'a ProgramNode, String> {
    only(
        program
            .nodes
            .iter()
            .filter(|node| {
                node.kind == role
                    && node.parent == Some(parent.id)
                    && node.site.bytes.start >= parent.site.bytes.start
                    && node.site.bytes.end <= parent.site.bytes.end
            })
            .collect(),
        "dialog arm direct child",
    )
}

pub(in super::super) fn call_node<'a>(
    source: &'a SourceProgram,
    link: &CallLink,
    kind: ExpressionKind,
) -> Result<&'a ProgramNode, String> {
    only(
        source
            .nodes
            .iter()
            .filter(|node| {
                node.kind == NodeKind::Expression
                    && node.expression == Some(kind)
                    && node.site == link.call
            })
            .collect(),
        "dispatch typed call",
    )
}

pub(in super::super) fn ancestor<'a>(
    source: &'a SourceProgram,
    mut current: &'a ProgramNode,
    kind: NodeKind,
) -> Result<&'a ProgramNode, String> {
    while let Some(index) = current.parent {
        if index >= current.id {
            return Err("dispatch parent order differs".into());
        }
        current = source
            .nodes
            .get(index)
            .filter(|node| node.id == index)
            .ok_or("dispatch parent missing")?;
        if current.kind == kind {
            return Ok(current);
        }
    }
    Err("dispatch call outside expected branch".into())
}

pub(in super::super) fn guarded<'a>(
    source: &SourceProgram,
    condition: &FixedAstSite,
    target: &str,
    links: &'a [CallLink],
) -> Result<&'a FixedAstSite, String> {
    let guard = only(
        source
            .nodes
            .iter()
            .filter(|node| node.kind == NodeKind::Condition && node.site == *condition)
            .collect(),
        "continuation condition",
    )?;
    let link = only(
        links
            .iter()
            .filter(|link| link.from == source.id && link.to == target)
            .collect(),
        "continuation call",
    )?;
    let call = call_node(source, link, ExpressionKind::MethodCall)?;
    let branch = ancestor(source, call, NodeKind::Then)?;
    require_guard(source, guard, branch, call)?;
    Ok(&link.call)
}

fn require_guard(
    source: &SourceProgram,
    guard: &ProgramNode,
    branch: &ProgramNode,
    call: &ProgramNode,
) -> Result<(), String> {
    let owner = guard
        .parent
        .and_then(|id| source.nodes.get(id))
        .ok_or("guard missing")?;
    /* WHY: 同名のメソッドでも、値を取り出した if の成功側以外は継続先ではない。 */
    if owner.kind != NodeKind::Expression
        || owner.expression != Some(ExpressionKind::If)
        || owner.id >= guard.id
        || guard.id >= branch.id
        || !contains(&owner.site, &guard.site)
        || !contains(&owner.site, &branch.site)
        || guard.parent != Some(owner.id)
        || branch.parent != Some(owner.id)
        || !contains(&branch.site, &call.site)
    {
        return Err("continuation call detached from guard".into());
    }
    Ok(())
}
