use super::{WorkspaceAppOwner, WorkspaceOperation, WorkspaceOwnerFault};
use crate::{DocumentAdmissionError, GroupLifecycleAction, WorkspaceSaveReport};
use std::rc::Rc;

type Session = crate::workspace_owner::projection::tabs::RetainedTabSession;
type ResultType = Result<
    WorkspaceOperation<Result<WorkspaceSaveReport, DocumentAdmissionError>>,
    WorkspaceOwnerFault,
>;

fn attribute(action: &GroupLifecycleAction) -> Option<(&str, &str, bool)> {
    match action {
        GroupLifecycleAction::Rename { id, name } => Some((id, name, true)),
        GroupLifecycleAction::Recolor { id, color_hex } => Some((id, color_hex, false)),
        _ => None,
    }
}

pub(super) fn capture(
    owner: &WorkspaceAppOwner,
    action: &GroupLifecycleAction,
) -> Option<Rc<Session>> {
    let (id, _, _) = attribute(action)?;
    owner
        .context
        .groups
        .groups()
        .iter()
        .find(|group| group.id == id)?;
    owner
        .projection
        .retained_tabs
        .as_ref()
        .filter(|session| session.eligible_display_carry())
        .cloned()
}

pub(super) fn finish(
    owner: &WorkspaceAppOwner,
    action: &GroupLifecycleAction,
    session: Option<Rc<Session>>,
    result: &ResultType,
) {
    let Some(session) = session else { return };
    let Some((id, value, rename)) = attribute(action) else {
        return;
    };
    let current = current_attribute(owner, id, value, rename);
    let same_slot = owner
        .projection
        .retained_tabs
        .as_ref()
        .is_some_and(|slot| Rc::ptr_eq(slot, &session));
    if succeeded(result) && current && same_slot {
        session.permit_display_carry();
    }
}

fn succeeded(result: &ResultType) -> bool {
    result.as_ref().is_ok_and(|operation| {
        operation.binding_epoch.is_ok()
            && operation
                .outcome
                .as_ref()
                .is_ok_and(|report| !report.has_failed())
    })
}

fn current_attribute(owner: &WorkspaceAppOwner, id: &str, value: &str, rename: bool) -> bool {
    owner.context.groups.groups().iter().any(|group| {
        group.id == id
            && if rename {
                group.name == value
            } else {
                group.color_hex == value
            }
    })
}
