use super::{Scenario, TestResult};
use std::path::{Path, PathBuf};

type Snapshot = (
    Vec<crate::TextTabGroup>,
    Vec<crate::WorkspaceDocumentView>,
    crate::ActiveDocumentView,
    Option<usize>,
    Result<u64, crate::WorkspaceOwnerFault>,
    crate::CallerOwnedDocuments,
    Vec<(PathBuf, Vec<u8>)>,
);

pub(super) fn capture(scenario: &Scenario) -> TestResult<Snapshot> {
    let mut files = Vec::new();
    collect(scenario._directory.path(), &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));
    let owner = scenario.owner.borrow();
    let view = owner.view();
    Ok((
        view.groups.groups().to_vec(),
        view.documents,
        view.active,
        view.raw_active_index,
        view.binding_epoch,
        view.settings.clone(),
        files,
    ))
}

fn collect(root: &Path, files: &mut Vec<(PathBuf, Vec<u8>)>) -> TestResult {
    for entry in std::fs::read_dir(root)? {
        let path = entry?.path();
        if path.is_dir() {
            collect(&path, files)?;
        } else {
            files.push((path.clone(), std::fs::read(path)?));
        }
    }
    Ok(())
}
