use super::super::{
    Doc, MediaResult, ORIGINAL, Path, PathBuf, PreparedMedia, SECONDARY, Stage, StorybookArgs,
    StorybookHost, fs,
};
use crate::functional_run::FunctionalRunState;

pub(super) fn fixture() -> MediaResult<(tempfile::TempDir, PathBuf)> {
    let directory = tempfile::tempdir()?;
    let root = directory.path().join("workspace");
    fs::create_dir(&root)?;
    fs::write(root.join("document.md"), ORIGINAL)?;
    fs::write(root.join("second.md"), SECONDARY)?;
    Ok((directory, fs::canonicalize(root)?))
}

pub(super) fn args(root: &Path, output: &Path) -> MediaResult<StorybookArgs> {
    Ok(StorybookArgs::parse(
        [
            "--motion-artifact".into(),
            "--workspace-path".into(),
            root.display().to_string(),
            "--artifact-output".into(),
            output.display().to_string(),
            "--frames".into(),
            PreparedMedia::stage_count().to_string(),
        ]
        .into_iter(),
    )?)
}

pub(super) fn actual_commit(host: &mut StorybookHost, root: &Path) -> MediaResult {
    host.prepare_input_case(root)?;
    host.input_focus_text()?;
    host.input_events(FunctionalRunState::select_all())?;
    host.input_events(Stage::Preedit.input().events)?;
    Ok(())
}

pub(super) fn undo_after_media_failure(host: &mut StorybookHost, root: &Path) -> MediaResult {
    host.probe_functional_frame()?;
    host.expect_document("media failure keeps edit", root, Doc::TYPED)?;
    host.expect_case_disk(root, ORIGINAL)?;
    host.input_toolbar("undo")?;
    host.expect_document("undo after media failure", root, Doc::UNDO_BOLD)?;
    Ok(host.expect_case_disk(root, ORIGINAL)?)
}
