use super::{BootstrapEvent, WorkspaceBootstrap};
use super::{WorkspaceBootstrapInput, WorkspaceBootstrapReport};
use crate::{
    TextTabGroups, WorkspaceAppOwner, WorkspaceNavigationCoordinator, WorkspaceOwnerContext,
};

pub(super) fn owner(
    input: WorkspaceBootstrapInput,
    coordinator: WorkspaceNavigationCoordinator,
    groups: TextTabGroups,
    mut report: WorkspaceBootstrapReport,
) -> WorkspaceBootstrap {
    let context = WorkspaceOwnerContext {
        groups,
        store: input.store,
        documents: input.documents,
        workspace: input.workspace,
        settings_save_error: None,
        policy: input.policy,
    };
    let mut owner = WorkspaceAppOwner::new(coordinator, context);
    report.events.push(BootstrapEvent::OwnerSeeded);
    report
        .events
        .push(BootstrapEvent::FinalSave(owner.bootstrap_save()));
    WorkspaceBootstrap { owner, report }
}
