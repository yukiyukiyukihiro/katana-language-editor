use super::super::{
    legacy::ast::only,
    links::{
        matching,
        placement::{ancestor, call_node, contains},
        program,
    },
};
use super::{
    ExpressionKind, NodeKind, ProgramNode, SourceProgram, ValidatedFamilyCd, identity, site,
    targets::Targets,
};

impl ValidatedFamilyCd {
    pub(super) fn temporary_sites(&self, chain: &str) -> Result<Targets<'_>, String> {
        let source = &self.evidence;
        let current = program(&source.programs, "file_current")?;
        let temp = program(&source.programs, "file_temporary")?;
        let link = only(
            source
                .links
                .iter()
                .filter(|link| link.from == current.id && link.to == temp.id)
                .collect(),
            "temporary workspace route",
        )?;
        let call = call_node(current, link, ExpressionKind::Call)?;
        let body = ancestor(current, call, NodeKind::Then)?;
        let guard = exact(
            current,
            "app.state.workspace.data.is_none()",
            NodeKind::Condition,
        )?;
        if !contains(&body.site, &call.site)
            || !std::ptr::eq(site::enclosing_guard(current, body)?, guard)
        {
            return Err("temporary workspace caller guard differs".into());
        }
        let proof = identity::digest(&(chain, temp, link, guard))?;
        let mut sites = Targets::new("file_temporary", proof);
        sites.invalid_file(temp)?;
        sites.missing_parent(temp)?;
        Ok(sites)
    }
}

fn exact<'a>(
    source: &'a SourceProgram,
    raw: &str,
    kind: NodeKind,
) -> Result<&'a ProgramNode, String> {
    only(matching(source, raw, kind)?, raw)
}

fn sibling<'a>(
    source: &'a SourceProgram,
    node: &ProgramNode,
    kind: NodeKind,
) -> Result<&'a ProgramNode, String> {
    only(
        source
            .nodes
            .iter()
            .filter(|other| {
                other.kind == kind && other.parent == node.parent && other.parent.is_some()
            })
            .collect(),
        "temporary workspace branch body",
    )
}

impl<'a> Targets<'a> {
    fn invalid_file(&mut self, source: &'a SourceProgram) -> Result<(), String> {
        let guard = exact(
            source,
            "!Self::is_openable_file(app, &path)",
            NodeKind::Condition,
        )?;
        let body = sibling(source, guard, NodeKind::Then)?;
        if !std::ptr::eq(site::enclosing_guard(source, body)?, guard) {
            return Err("temporary invalid file condition differs".into());
        }
        self.add("if", source, guard, guard, "invalid_file")?;
        self.add("if_then", source, body, guard, "invalid_file")?;
        self.add(
            "return",
            source,
            early_return(source, body)?,
            guard,
            "invalid_file",
        )
    }

    fn missing_parent(&mut self, source: &'a SourceProgram) -> Result<(), String> {
        let pattern = exact(source, "Some(parent_dir)", NodeKind::Pattern)?;
        let init = exact(
            source,
            "path.parent().map(Path::to_path_buf)",
            NodeKind::Expression,
        )?;
        let stmt = ancestor(source, pattern, NodeKind::Statement)?;
        if pattern.parent != Some(stmt.id) || init.parent != pattern.parent {
            return Err("temporary parent extraction statement differs".into());
        }
        let body = sibling(source, pattern, NodeKind::Else)?;
        self.add("let_else", source, pattern, stmt, "missing_parent")?;
        self.add("let_else_body", source, body, stmt, "missing_parent")?;
        self.add(
            "return",
            source,
            early_return(source, body)?,
            stmt,
            "missing_parent",
        )
    }
}

fn early_return<'a>(
    source: &'a SourceProgram,
    body: &ProgramNode,
) -> Result<&'a ProgramNode, String> {
    /* WHY: 両方の早期終了で通知も return も同文のため、各本体の直下で区別する。 */
    let exit = only(
        source
            .nodes
            .iter()
            .filter(|node| {
                node.expression == Some(ExpressionKind::Return) && contains(&body.site, &node.site)
            })
            .collect(),
        "temporary workspace return",
    )?;
    let notice = invalid_notice(source, body)?;
    if !std::ptr::eq(ancestor(source, exit, body.kind)?, body)
        || !std::ptr::eq(
            ancestor(source, notice, NodeKind::Block)?,
            ancestor(source, exit, NodeKind::Block)?,
        )
        || notice.site.bytes.end > exit.site.bytes.start
    {
        return Err("temporary workspace early exit differs".into());
    }
    Ok(exit)
}

fn invalid_notice<'a>(
    source: &'a SourceProgram,
    body: &ProgramNode,
) -> Result<&'a ProgramNode, String> {
    only(
        matching(
            source,
            "Self::show_invalid_file(app, &path)",
            NodeKind::Expression,
        )?
        .into_iter()
        .filter(|node| contains(&body.site, &node.site))
        .collect(),
        "temporary invalid file notice",
    )
}
