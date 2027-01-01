use super::super::{
    continuations::result::file_arms,
    legacy::ast::only,
    links::{matching, placement::dialog_child, program},
    model::{ExpressionKind, NodeKind, SourceProgram},
};
use super::{ValidatedFamilyCd, identity, site, targets::Targets};

impl ValidatedFamilyCd {
    pub(super) fn dialog_sites(&self, chain: &str) -> Result<Targets<'_>, String> {
        let source = &self.evidence;
        let pick = program(&source.programs, "pick_file")?;
        let result = program(&source.programs, "file_result")?;
        let mut sites = Targets::new("file_dialog", identity::digest(&(chain, pick, result))?);
        sites.add_headless(pick)?;
        for (arm, outcome) in file_arms(result, &source.links)? {
            for (kind, role) in [
                ("match", NodeKind::Pattern),
                ("match_body", NodeKind::Expression),
            ] {
                let node = dialog_child(result, arm, role)?;
                sites.add(kind, result, node, arm, outcome)?;
            }
        }
        Ok(sites)
    }
}

impl<'a> Targets<'a> {
    fn add_headless(&mut self, pick: &'a SourceProgram) -> Result<(), String> {
        let guard = only(
            matching(
                pick,
                "crate::shell_ui::ShellUiOps::is_headless()",
                NodeKind::Condition,
            )?,
            "file dialog headless guard",
        )?;
        self.add("if", pick, guard, guard, "headless")?;
        for (kind, role, expression) in [
            ("if_then", NodeKind::Then, None),
            ("return", NodeKind::Expression, Some(ExpressionKind::Return)),
        ] {
            let node = only(
                pick.nodes
                    .iter()
                    .filter(|node| node.kind == role && node.expression == expression)
                    .collect(),
                "file dialog headless branch",
            )?;
            if !std::ptr::eq(site::enclosing_guard(pick, node)?, guard) {
                return Err("file dialog guard differs".into());
            }
            self.add(kind, pick, node, guard, "headless")?;
        }
        Ok(())
    }
}
