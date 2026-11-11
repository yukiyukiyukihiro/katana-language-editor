use super::{StorybookHost, TestResult};
use crate::args::StorybookMode;
use crate::functional_run::FunctionalRunError;

#[test]
fn contract_check_keeps_the_input_workspace_unchanged() -> TestResult {
    let directory = tempfile::tempdir()?;
    std::fs::write(directory.path().join("document.md"), "caller input\n")?;
    let mut host = StorybookHost::functional_workspace(directory.path())?;
    let before = snapshot(directory.path())?;

    let result = host.run_functional_check(StorybookMode::ContractCheck);
    assert!(matches!(
        result,
        Err(FunctionalRunError::Incomplete(StorybookMode::ContractCheck))
            | Err(FunctionalRunError::ScenarioFailures {
                mode: StorybookMode::ContractCheck,
                ..
            })
    ));
    assert_eq!(snapshot(directory.path())?, before);
    Ok(())
}

type Snapshot = Vec<(std::path::PathBuf, Vec<u8>)>;

fn snapshot(root: &std::path::Path) -> Result<Snapshot, std::io::Error> {
    let mut entries = Vec::new();
    collect_files(root, root, &mut entries)?;
    entries.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(entries)
}

fn collect_files(
    root: &std::path::Path,
    directory: &std::path::Path,
    entries: &mut Snapshot,
) -> Result<(), std::io::Error> {
    for entry in std::fs::read_dir(directory)? {
        let path = entry?.path();
        if path.is_dir() {
            collect_files(root, &path, entries)?;
            continue;
        }
        let relative = path
            .strip_prefix(root)
            .map_err(std::io::Error::other)?
            .to_path_buf();
        entries.push((relative, std::fs::read(path)?));
    }
    Ok(())
}
