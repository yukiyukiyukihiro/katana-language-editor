use super::{EXPECTED_COMMIT, SEED, capture};
use crate::{functional_run::FunctionalRunState, host_types::StorybookHost};
use std::fs;

mod join;

type TestResult = Result<(), Box<dyn std::error::Error>>;

#[test]
fn synthetic_document_binds_actual_kuc_media_and_rejects_stale_receipt() -> TestResult {
    let workspace = tempfile::tempdir()?;
    let expected = format!("{SEED}{EXPECTED_COMMIT}");
    fs::write(workspace.path().join("document.md"), &expected)?;
    let mut host = StorybookHost::functional_workspace(workspace.path())?;
    let context = egui::Context::default();
    context.enable_accesskit();
    let (old, _) = host.run_captured(&context, FunctionalRunState::input(), true, None)?;
    let (mut current, _) = host.run_captured(&context, FunctionalRunState::input(), true, None)?;
    let output = tempfile::tempdir()?;
    let media = capture(&current, output.path(), EXPECTED_COMMIT)?;
    assert_eq!(media.observation.measurement.final_text, expected);
    assert!(media.observation.crop.has_colored_pixels);
    assert!(output.path().join(media.media.image_path).is_file());
    assert!(output.path().join(media.media.manifest_path).is_file());
    current.receipt = old.receipt;
    let stale_output = tempfile::tempdir()?;
    assert!(capture(&current, stale_output.path(), EXPECTED_COMMIT).is_err());
    assert_eq!(fs::read_dir(stale_output.path())?.count(), 0);
    Ok(())
}
