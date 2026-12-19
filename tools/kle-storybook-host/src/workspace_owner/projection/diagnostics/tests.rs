use super::super::tests::fixture::Fixture;
use super::{
    DiagnosticId, WorkspaceAppOwner, WorkspaceDiagnosticNavigation,
    WorkspaceDiagnosticNavigationError, WorkspaceLeaseProvider,
};
use crate::{SelectionIntent, WorkspaceBulkClose};
use katana_language_editor::HostProjectionProvider;
use std::{cell::RefCell, path::Path, path::PathBuf, rc::Rc};

type TestResult<T = ()> = Result<T, Box<dyn std::error::Error>>;

#[test]
fn diagnostic_navigation_rejects_foreign_root_and_unknown_id() -> TestResult {
    let case = Case::new()?;
    let foreign = WorkspaceLeaseProvider::new(Rc::clone(&case.owner));
    let (navigation, id) = case.issue()?;
    assert!(matches!(
        foreign.activate_diagnostic(navigation, &id),
        Err(WorkspaceDiagnosticNavigationError::StaleProjection)
    ));
    let same = case.provider.diagnostic_navigation()?;
    assert!(matches!(
        case.provider
            .activate_diagnostic(same, &DiagnosticId::new("unknown")),
        Err(WorkspaceDiagnosticNavigationError::UnknownTarget)
    ));
    case.assert_not_jumped();
    Ok(())
}

#[test]
fn diagnostic_navigation_rejects_a_new_lease_and_keeps_unchanged_row_identity() -> TestResult {
    let mut case = Case::new()?;
    let (navigation, id) = case.issue()?;
    case.provider.synchronize_lease().map_err(debug)?;
    let (_, next) = case.issue()?;
    assert_eq!(id, next);
    assert!(matches!(
        case.provider.activate_diagnostic(navigation, &id),
        Err(WorkspaceDiagnosticNavigationError::StaleProjection)
    ));
    case.assert_not_jumped();
    Ok(())
}

#[test]
fn diagnostic_navigation_rejects_a_reserved_but_unissued_revision() -> TestResult {
    let case = Case::new()?;
    let (navigation, id) = case.issue()?;
    case.owner.borrow_mut().allocate_workspace_projection()?;
    assert!(matches!(
        case.provider.diagnostic_navigation(),
        Err(WorkspaceDiagnosticNavigationError::StaleProjection)
    ));
    assert!(matches!(
        case.provider.activate_diagnostic(navigation, &id),
        Err(WorkspaceDiagnosticNavigationError::StaleProjection)
    ));
    case.assert_not_jumped();
    Ok(())
}

#[test]
fn diagnostic_navigation_requires_reissue_after_a_tab_switch() -> TestResult {
    let mut case = Case::new()?;
    let (old, id) = case.issue()?;
    case.owner
        .borrow_mut()
        .select_document(&case.path, SelectionIntent::Foreground)?
        .binding_epoch?;
    assert!(matches!(
        case.provider.diagnostic_navigation(),
        Err(WorkspaceDiagnosticNavigationError::StaleProjection)
    ));
    assert!(matches!(
        case.provider.activate_diagnostic(old, &id),
        Err(WorkspaceDiagnosticNavigationError::StaleProjection)
    ));
    assert_eq!(case.owner.borrow().view().scroll_to_line, None);

    case.provider.synchronize_lease().map_err(debug)?;
    let (new, new_id) = case.issue()?;
    assert_eq!(id, new_id);
    case.provider
        .activate_diagnostic(new, &new_id)?
        .binding_epoch?;
    assert!(case.owner.borrow().view().scroll_to_line.is_some());
    Ok(())
}

#[test]
fn diagnostic_navigation_rejects_outdated_text_before_the_next_refresh() -> TestResult {
    let case = Case::new()?;
    let (navigation, id) = case.issue()?;
    std::fs::write(&case.path, "# Title\n\nNot the diagnosed paragraph.\n")?;
    assert!(matches!(
        case.provider.activate_diagnostic(navigation, &id),
        Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic)
    ));
    case.assert_not_jumped();
    Ok(())
}

mod presentation;
mod snapshot;

#[test]
fn diagnostic_navigation_rejects_a_reopened_record_with_its_old_cache() -> TestResult {
    let case = Case::new()?;
    let (navigation, id) = case.issue()?;
    {
        let mut owner = case.owner.borrow_mut();
        owner
            .close_documents_bulk(WorkspaceBulkClose::Others(0))?
            .binding_epoch?;
        owner
            .select_document(&case.path, SelectionIntent::Background)?
            .binding_epoch?;
    }
    let (_, reopened) = case.issue()?;
    assert_ne!(id, reopened);
    assert!(matches!(
        case.provider.activate_diagnostic(navigation, &id),
        Err(WorkspaceDiagnosticNavigationError::StaleDiagnostic)
    ));
    case.assert_not_jumped();
    Ok(())
}

struct Case {
    _directory: tempfile::TempDir,
    path: PathBuf,
    owner: Rc<RefCell<WorkspaceAppOwner>>,
    provider: WorkspaceLeaseProvider,
}

impl Case {
    fn new() -> TestResult<Self> {
        let fixture = Fixture::new(Some(0))?;
        let path = fixture.directory.path().join("diagnostic.md");
        std::fs::write(&path, "# Title\n\nMissing final newline")?;
        let mut owner = fixture.owner;
        owner
            .select_document(&path, SelectionIntent::Background)?
            .binding_epoch?;
        owner.diagnostic_report()?;
        let owner = Rc::new(RefCell::new(owner));
        let mut provider = WorkspaceLeaseProvider::new(Rc::clone(&owner));
        provider.retain_lease().map_err(debug)?;
        Ok(Self {
            _directory: fixture.directory,
            path,
            owner,
            provider,
        })
    }

    fn issue(&self) -> TestResult<(WorkspaceDiagnosticNavigation, DiagnosticId)> {
        let navigation = self.provider.diagnostic_navigation()?;
        let id = md047_id(&navigation, &self.path)?;
        Ok((navigation, id))
    }

    fn assert_not_jumped(&self) {
        assert_eq!(self.owner.borrow().view().raw_active_index, Some(0));
        assert_eq!(self.owner.borrow().view().scroll_to_line, None);
    }
}

fn md047_id(navigation: &WorkspaceDiagnosticNavigation, path: &Path) -> TestResult<DiagnosticId> {
    navigation
        .rows()
        .iter()
        .find(|row| row.diagnostic.file == path && row.diagnostic.rule_id == "MD047")
        .map(|row| row.id().clone())
        .ok_or_else(|| "MD047 missing from diagnostic navigation".into())
}

fn debug(error: impl std::fmt::Debug) -> Box<dyn std::error::Error> {
    format!("{error:?}").into()
}
