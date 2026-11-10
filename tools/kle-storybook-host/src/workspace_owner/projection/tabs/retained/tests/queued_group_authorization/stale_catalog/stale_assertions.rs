#![cfg(test)]

use super::super::super::RetainedTabSession;
use super::super::support::{Case, TestResult};
use crate::WorkspaceOwnerFault;
use std::{io, path::Path, rc::Rc};

pub(super) type Snapshot = (
    crate::ActiveDocumentView,
    Option<usize>,
    Vec<crate::WorkspaceDocumentView>,
    Vec<crate::TextTabGroup>,
    crate::CallerOwnedDocuments,
    Result<u64, WorkspaceOwnerFault>,
    u64,
    Vec<Option<Vec<u8>>>,
);

pub(super) fn capture(case: &Case) -> TestResult<Snapshot> {
    let owner = case.owner.borrow();
    let view = owner.view();
    Ok((
        view.active,
        view.raw_active_index,
        view.documents,
        view.groups.groups().to_vec(),
        view.settings.clone(),
        view.binding_epoch,
        owner.projection.revision,
        fixture_files(case)?,
    ))
}

pub(super) fn assert_stale(case: &mut Case, fresh: &Rc<RetainedTabSession>) -> TestResult {
    let before = capture(case)?;
    assert!(fresh.active.get());
    assert!(matches!(
        case.owner.borrow_mut().apply_pending_group_popup_action(),
        Err(crate::GroupPopupApplyError::ProjectionChanged)
    ));
    assert!(case.owner.borrow().pending_group_popup_action().is_none());
    assert_eq!(capture(case)?, before);
    assert!(fresh.active.get());
    assert!(fresh.matches_owner(&case.owner.borrow()));
    assert!(
        case.owner
            .borrow()
            .projection
            .retained_tabs
            .as_ref()
            .is_some_and(|s| Rc::ptr_eq(fresh, s))
    );
    assert!(
        case.owner
            .borrow_mut()
            .apply_pending_group_popup_action()?
            .is_none()
    );
    Ok(())
}

fn fixture_files(case: &Case) -> TestResult<Vec<Option<Vec<u8>>>> {
    case.paths
        .iter()
        .map(|path| read_optional(path))
        .chain(
            [
                case.directory.path().join("settings.json"),
                case.directory.path().join("global.json"),
            ]
            .iter()
            .map(|path| read_optional(path)),
        )
        .collect::<io::Result<Vec<_>>>()
        .map_err(Into::into)
}

fn read_optional(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match std::fs::read(path) {
        Ok(contents) => Ok(Some(contents)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

pub(super) fn assert_old_projection_logged(log: &crate::WorkspaceTabLog) {
    assert!(matches!(
        log.drain().as_slice(),
        [crate::WorkspaceTabOutcome::Rejected(
            crate::WorkspaceTabRejection::OldProjection
        )]
    ));
}

pub(super) fn assert_fresh_session(case: &Case, fresh: &Rc<RetainedTabSession>) {
    assert!(fresh.active.get());
    assert!(fresh.matches_owner(&case.owner.borrow()));
    assert!(
        case.owner
            .borrow()
            .projection
            .retained_tabs
            .as_ref()
            .is_some_and(|session| Rc::ptr_eq(fresh, session))
    );
}
