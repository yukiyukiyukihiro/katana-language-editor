mod apply;
mod finish;
mod parse;
mod registration;
mod settings;
mod source;
mod types;

use crate::{TextTabGroup, TextTabGroups, WorkspaceNavigationCoordinator};
use std::path::PathBuf;
pub use types::{
    BootstrapClipboard, BootstrapEffect, BootstrapEvent, BootstrapLoad, BootstrapParse,
    BootstrapSource, WorkspaceBootstrap, WorkspaceBootstrapError, WorkspaceBootstrapInput,
    WorkspaceBootstrapReport,
};

#[derive(Default)]
struct RestorePlan {
    tabs: Vec<(PathBuf, bool)>,
    raw_active: Option<usize>,
    groups: Vec<TextTabGroup>,
}

impl WorkspaceBootstrap {
    pub fn restore(mut input: WorkspaceBootstrapInput) -> Result<Self, WorkspaceBootstrapError> {
        let root = input
            .workspace
            .root
            .clone()
            .filter(|path| !path.as_os_str().is_empty())
            .ok_or(WorkspaceBootstrapError::MissingRoot)?;
        let options = settings::read(&input.documents)?;
        let mut report = WorkspaceBootstrapReport::default();
        let mut plan = source::restore(&mut input, &options, &root, &mut report);
        registration::register_and_save(&mut input, &root, &options, &mut report)?;
        apply::filter(&mut plan, &mut report);
        let coordinator = WorkspaceNavigationCoordinator::bootstrap_records(
            &plan.tabs,
            plan.raw_active,
            input.policy,
            input.clipboard,
            &mut report,
        )?;
        Ok(finish::owner(
            input,
            coordinator,
            TextTabGroups::new(plan.groups),
            report,
        ))
    }
}

#[cfg(test)]
mod tests;
