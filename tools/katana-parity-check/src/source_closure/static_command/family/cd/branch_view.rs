use super::super::{identity, specs::FileCommandKey};
use super::{
    ValidatedFamilyCd, legacy,
    model::{ExpressionKind, NodeKind, ProgramNode, SourceProgram},
};
use crate::source_closure::{
    artifact_model::BranchRecord, edge_model::ClosureEdge, fingerprint::sha256_hex,
    requirement_diagnostic::file_command_route::shortcut_arbitration::tokens,
    requirement_reference_catalog::model::SyntaxEvidence,
};

mod dialog;
mod index;
mod site;
mod targets;
mod temporary;
#[cfg(test)]
mod tests;

const PROGRAM: &str = "file_current";
const PATH: &str = "crates/katana-ui/src/app/action/file_open.rs";
const SYMBOL: &str = "impl::open_in_current_workspace";
const CHAIN: &[(&str, &str)] = &[
    ("primary", "secondary"),
    ("secondary", "pick_file"),
    ("pick_file", "file_result"),
    ("file_result", "file_current"),
    ("file_current", "file_temporary"),
    ("file_current", "select_document"),
    ("file_temporary", "workspace_wrapper"),
];

impl ValidatedFamilyCd {
    pub(in crate::source_closure) fn file_current_source(&self) -> Result<&str, String> {
        let file = legacy::ast::only(
            self.evidence
                .ab
                .bundle
                .files
                .iter()
                .filter(|file| file.path == PATH)
                .collect(),
            "FileCurrent source",
        )?;
        std::str::from_utf8(&file.bytes).map_err(|error| error.to_string())
    }

    pub(in crate::source_closure) fn file_current_matcher(
        &self,
    ) -> Result<index::FileCurrentView<'_>, String> {
        index::FileCurrentView::new(self)
    }

    #[cfg(test)]
    pub(in crate::source_closure) fn file_current_branch_identity(
        &self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        byte_site: Option<&SyntaxEvidence>,
        source_sha256: &str,
    ) -> Result<Option<(String, String)>, String> {
        self.file_current_matcher()?
            .identity(branch, edge, byte_site, source_sha256)
    }

    pub(in crate::source_closure) fn file_current_chain_identity(&self) -> Result<String, String> {
        let command = legacy::ast::only(
            self.evidence
                .commands
                .iter()
                .filter(|command| command.key == FileCommandKey::OpenFileCurrent)
                .collect(),
            "FileCurrent command",
        )?;
        if !command.program_ids.contains(&PROGRAM) {
            return Err("FileCurrent command lost its exact program".into());
        }
        let links = chain_links(self)?;
        identity::digest(&(
            &self.evidence.ab.parents,
            command,
            links,
            &self.evidence.continuations,
        ))
    }
}

fn branch_kind(kind: &str) -> Option<NodeKind> {
    match kind {
        "if" => Some(NodeKind::Condition),
        "if_then" => Some(NodeKind::Then),
        "return" => Some(NodeKind::Expression),
        _ => None,
    }
}

fn chain_links(checked: &ValidatedFamilyCd) -> Result<Vec<&super::model::CallLink>, String> {
    CHAIN
        .iter()
        .map(|&(from, to)| {
            legacy::ast::only(
                checked
                    .evidence
                    .links
                    .iter()
                    .filter(|link| link.from == from && link.to == to)
                    .collect(),
                "FileCurrent call chain",
            )
        })
        .collect()
}

pub(in crate::source_closure) struct FileOpenView<'a> {
    current: index::FileCurrentView<'a>,
    dialog: targets::Targets<'a>,
    temporary: targets::Targets<'a>,
}

impl ValidatedFamilyCd {
    pub(in crate::source_closure) fn file_open_view(&self) -> Result<FileOpenView<'_>, String> {
        let current = self.file_current_matcher()?;
        Ok(FileOpenView {
            dialog: self.dialog_sites(&current.chain)?,
            temporary: self.temporary_sites(&current.chain)?,
            current,
        })
    }
}

impl FileOpenView<'_> {
    pub(in crate::source_closure) fn identity(
        &mut self,
        branch: &BranchRecord,
        edge: &ClosureEdge,
        site: Option<&SyntaxEvidence>,
        source: &str,
    ) -> Result<Option<(String, String)>, String> {
        if let Some(proof) = self.current.identity(branch, edge, site, source)? {
            return Ok(Some(proof));
        }
        for group in [&mut self.dialog, &mut self.temporary] {
            if let Some(proof) = group.take(branch, edge, site, source)? {
                return Ok(Some(proof));
            }
        }
        Ok(None)
    }

    pub(in crate::source_closure) fn finish(self) -> Result<(), String> {
        self.dialog.finish()?;
        self.temporary.finish()
    }
}
