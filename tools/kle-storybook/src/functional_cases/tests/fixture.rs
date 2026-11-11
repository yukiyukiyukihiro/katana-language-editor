use super::TestResult;
use crate::functional_cases::{ExpectedDocument, ORIGINAL, SECONDARY};
use crate::host_types::StorybookHost;
use kle_storybook_host::WorkspaceAppOwner;
use std::{cell::RefCell, path::PathBuf, rc::Rc};

pub(super) struct CaseFixture {
    pub(super) directory: tempfile::TempDir,
    pub(super) root: PathBuf,
    pub(super) host: StorybookHost,
    owner: Rc<RefCell<WorkspaceAppOwner>>,
}

impl CaseFixture {
    pub(super) fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let directory = Self::files()?;
        let root = std::fs::canonicalize(directory.path())?;
        let host = StorybookHost::functional_workspace(&root)?;
        Self::from_host(directory, root, host)
    }

    pub(super) fn read_only() -> Result<Self, Box<dyn std::error::Error>> {
        let directory = Self::files()?;
        let root = std::fs::canonicalize(directory.path())?;
        let host = StorybookHost::read_only_contract_workspace(&root)?;
        Self::from_host(directory, root, host)
    }

    fn files() -> Result<tempfile::TempDir, std::io::Error> {
        let directory = tempfile::tempdir()?;
        std::fs::write(directory.path().join("document.md"), ORIGINAL)?;
        std::fs::write(directory.path().join("second.md"), SECONDARY)?;
        Ok(directory)
    }

    fn from_host(
        directory: tempfile::TempDir,
        root: PathBuf,
        host: StorybookHost,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let owner = Rc::clone(&host.workspace.as_ref().ok_or("workspace missing")?.owner);
        Ok(Self {
            directory,
            root,
            host,
            owner,
        })
    }

    pub(super) fn assert_owner(&self) -> TestResult {
        let workspace = self.host.workspace.as_ref().ok_or("workspace missing")?;
        assert!(Rc::ptr_eq(&self.owner, &workspace.owner));
        assert_eq!(
            self.owner.try_borrow()?.view().workspace.root.as_ref(),
            Some(&self.root)
        );
        assert!(self.directory.path().exists());
        Ok(())
    }
}

#[test]
fn real_fs_initial_end_cursor_is_preserved_by_first_shared_frame() -> TestResult {
    let mut fixture = CaseFixture::new()?;
    fixture.host.expect_document(
        "bootstrap end cursor",
        &fixture.root,
        ExpectedDocument::INITIAL,
    )?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.host.prepare_input_case(&fixture.root)?;
    fixture.host.expect_document(
        "first shared frame preserves end cursor",
        &fixture.root,
        ExpectedDocument::INITIAL,
    )?;
    fixture.host.expect_case_disk(&fixture.root, ORIGINAL)?;
    fixture.assert_owner()?;
    Ok(())
}
