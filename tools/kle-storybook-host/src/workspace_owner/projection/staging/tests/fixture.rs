use super::super::super::tests::fixture::Fixture;
use super::*;

pub(super) struct Parts {
    pub(super) host: crate::FunctionalEditorHost,
    pub(super) disk: Vec<(std::path::PathBuf, Vec<u8>)>,
    pub(super) provider: WorkspaceLeaseProvider,
    _directory: tempfile::TempDir,
}

pub(super) fn provider_with_fixture() -> TestResult<Parts> {
    let fixture = Fixture::new(Some(0))?;
    let host = fixture.hosts[0].clone();
    let disk = fixture.disk()?;
    Ok(Parts {
        host,
        disk,
        provider: provider(fixture.owner),
        _directory: fixture.directory,
    })
}
