use super::{BFixture, TestResult, expected, read};
use crate::{
    DirectDocumentRestoreReport, GroupDocumentAddReport, GroupDocumentOpenContext,
    PendingDocumentOpenReport, TextAccessPolicy, WorkspaceNavigationCoordinator,
};
use std::{fs, path::PathBuf};

impl BFixture {
    fn c_parts(
        &mut self,
        read_only: bool,
    ) -> (
        &mut WorkspaceNavigationCoordinator,
        GroupDocumentOpenContext<'_>,
    ) {
        let Self {
            nav,
            groups,
            store,
            documents,
            workspace,
            error,
            root: _root,
        } = self;
        (
            nav,
            GroupDocumentOpenContext {
                groups,
                store,
                documents,
                workspace,
                settings_save_error: error,
                policy: TextAccessPolicy { read_only },
            },
        )
    }

    pub(super) fn c_add(
        &mut self,
        id: &str,
        paths: Vec<PathBuf>,
        ro: bool,
    ) -> GroupDocumentAddReport {
        let (nav, context) = self.c_parts(ro);
        nav.add_group_and_open(id, paths, context)
    }

    pub(super) fn c_poll(&mut self, ro: bool) -> PendingDocumentOpenReport {
        let (nav, context) = self.c_parts(ro);
        nav.poll_pending_document_open(context)
    }

    pub(super) fn c_restore(&mut self, ro: bool) -> Option<DirectDocumentRestoreReport> {
        let (nav, context) = self.c_parts(ro);
        nav.restore_closed_document(context)
    }
}

pub(super) fn pending(f: &BFixture) -> Vec<PathBuf> {
    f.nav
        .pending_document_opens()
        .map(std::path::Path::to_path_buf)
        .collect()
}

pub(super) fn disk(f: &BFixture) -> TestResult<Vec<Vec<u8>>> {
    [
        f.path("settings/settings.json"),
        f.path("global/workspace.json"),
        f.session_path()?,
    ]
    .iter()
    .map(|path| Ok(fs::read(path)?))
    .collect()
}

pub(super) fn all(
    f: &BFixture,
    tabs: &[(PathBuf, bool)],
    active: Option<usize>,
    expanded: &[PathBuf],
) -> TestResult {
    expected::all(f, tabs, active, expanded)
}

pub(super) fn with_groups(
    f: &BFixture,
    tabs: &[(PathBuf, bool)],
    active: Option<usize>,
    groups: serde_json::Value,
) -> TestResult {
    with_groups_expanded(f, tabs, active, groups, &["x".into()])
}

pub(super) fn with_groups_expanded(
    f: &BFixture,
    tabs: &[(PathBuf, bool)],
    active: Option<usize>,
    groups: serde_json::Value,
    expanded: &[PathBuf],
) -> TestResult {
    let paths = tabs
        .iter()
        .map(|(path, _pin)| path.clone())
        .collect::<Vec<_>>();
    let settings = expected::settings(&paths, active);
    assert_eq!(f.documents.settings(), settings);
    assert_eq!(read(&f.path("settings/settings.json"))?, settings);
    let global: serde_json::Value = serde_json::from_str(super::literals::GLOBAL_AFTER)?;
    assert_eq!(f.documents.global(), global);
    assert_eq!(read(&f.path("global/workspace.json"))?, global);
    let path = active
        .map(|i| tabs.get(i).ok_or("active tab"))
        .transpose()?
        .map(|t| t.0.as_path());
    let mut session = expected::session(tabs, path, expanded);
    session["groups"] = groups;
    expected::assert_session(f, session)
}
