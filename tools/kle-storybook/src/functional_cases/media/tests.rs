use super::{
    Doc, InputFailure, MediaOutput, MediaResult, ORIGINAL, PreparedMedia, Stage, StorybookHost, fs,
};
use crate::functional_run::{FunctionalRunError, FunctionalRunState};
use katana_ui_core::egui::{
    FullRootArtifactError, OpaqueRootArtifactReceiptError, VariableViewportMotionArtifactError,
};
mod index;
mod pairs;
mod support;
use support::{actual_commit, args, fixture, undo_after_media_failure};

#[test]
fn product_motion_retains_typed_incomplete_after_healthy_media() -> MediaResult {
    let (directory, root) = fixture()?;
    let path = directory.path().join("media");
    let error = crate::run(args(&root, &path)?)
        .err()
        .ok_or("partial media returned success")?;
    assert!(
        matches!(
            error.downcast_ref::<FunctionalRunError>(),
            Some(FunctionalRunError::Incomplete(
                crate::args::StorybookMode::MotionArtifact
            ))
        ),
        "expected typed incomplete after healthy media, actual error: {error:?}"
    );
    assert!(!path.join("search-motion-evidence.txt").exists());
    assert!(path.join("functional-stage-index.json").is_file());
    Ok(())
}

#[test]
fn motion_fixture_precheck_never_repairs_or_bootstraps_bad_input() -> MediaResult {
    let (directory, root) = fixture()?;
    let path = directory.path().join("media");
    let stages = PreparedMedia::stage_count();
    for frames in [stages - 1, stages + 1] {
        let mut invalid = args(&root, &path)?;
        invalid.frames = frames;
        assert!(crate::run(invalid).is_err());
    }
    fs::write(root.join("document.md"), "user content")?;
    assert!(crate::run(args(&root, &path)?).is_err());
    let document_content = fs::read_to_string(root.join("document.md"))?;
    assert_eq!(document_content, "user content");
    assert!(!root.join(".kle-demo").exists() && !path.exists());
    Ok(())
}

#[test]
fn occupied_output_and_partial_stage_are_not_overwritten() -> MediaResult {
    let (directory, root) = fixture()?;
    let path = directory.path().join("media");
    let output = MediaOutput::new(&path, &root)?;
    let occupied = MediaOutput::new(&path, &root)
        .err()
        .ok_or("occupied output accepted")?;
    assert!(
        matches!(occupied.downcast_ref::<std::io::Error>(), Some(error) if error.kind() == std::io::ErrorKind::AlreadyExists)
    );
    let partial = path.join("frame-000.manifest.json");
    fs::write(&partial, "previous partial output")?;
    let occupied_stage = output.next_stage().err().ok_or("occupied stage accepted")?;
    assert!(matches!(
        occupied_stage.downcast_ref::<InputFailure>(),
        Some(InputFailure::Observation("media stage is occupied"))
    ));
    assert_eq!(fs::read_to_string(partial)?, "previous partial output");
    assert!(!path.join("search-motion-evidence.txt").exists());
    Ok(())
}

#[test]
fn foreign_and_stale_real_closed_frames_cannot_be_adopted() -> MediaResult {
    let (directory, root) = fixture()?;
    let (_other_directory, other_root) = fixture()?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    let other = StorybookHost::functional_workspace(&other_root)?;
    let frame = host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    let foreign = frame
        .write_artifact(&other, directory.path(), "frame-000")
        .err()
        .ok_or("foreign frame accepted")?;
    assert!(matches!(
        foreign.downcast_ref::<InputFailure>(),
        Some(InputFailure::Observation("foreign or stale media frame"))
    ));
    let stale = host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    host.input_events(Vec::new())?;
    let stale = stale
        .write_artifact(&host, directory.path(), "frame-000")
        .err()
        .ok_or("stale frame accepted")?;
    assert!(matches!(
        stale.downcast_ref::<InputFailure>(),
        Some(InputFailure::Observation("foreign or stale media frame"))
    ));
    assert!(!directory.path().join("frame-000.png").exists());
    Ok(())
}

#[test]
fn discarded_root_pass_refuses_media_without_hiding_second_pass() -> MediaResult {
    let (_directory, root) = fixture()?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    let context = host.functional_context()?;
    let result = host.input_observed_frame(FunctionalRunState::input(), |_| {
        context.request_discard("same-root media discard regression");
        Ok(())
    });
    assert!(matches!(result, Err(InputFailure::MultipleRootPasses)));
    host.expect_document("discard owner unchanged", &root, Doc::INITIAL)?;
    host.expect_case_disk(&root, ORIGINAL)?;
    Ok(())
}

#[test]
fn real_edit_survives_public_media_writer_failure_and_real_undo() -> MediaResult {
    let (directory, root) = fixture()?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    actual_commit(&mut host, &root)?;
    let frame = host.input_observed_frame(Stage::Commit.input(), |_| Ok(()))?;
    host.expect_document("before media failure", &root, Doc::TYPED)?;
    let blocked = directory.path().join("blocked");
    fs::write(&blocked, "occupied file")?;
    let error = frame
        .write_artifact(&host, &blocked, "frame-000")
        .err()
        .ok_or("writer unexpectedly succeeded")?;
    assert!(
        matches!(error.downcast_ref::<OpaqueRootArtifactReceiptError>(), Some(OpaqueRootArtifactReceiptError::Artifact(FullRootArtifactError::CreateDirectory(source))) if source.kind() == std::io::ErrorKind::AlreadyExists)
    );
    assert_eq!(fs::read_to_string(blocked)?, "occupied file");
    undo_after_media_failure(&mut host, &root)?;
    assert!(!directory.path().join("search-motion-evidence.txt").exists());
    Ok(())
}

#[test]
fn actual_receipt_without_ime_cannot_complete_motion() -> MediaResult {
    let (directory, root) = fixture()?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    let path = directory.path().join("media");
    let mut output = MediaOutput::new(&path, &root)?;
    let frame = host.input_observed_frame(FunctionalRunState::input(), |_| Ok(()))?;
    host.expect_document("before incomplete sequence", &root, Doc::INITIAL)?;
    let id = output.next_stage()?;
    let receipt = frame.write_artifact(&host, output.directory(), &id)?;
    output.push(&id, receipt)?;
    let error = output.finish().err().ok_or("missing IME accepted")?;
    assert!(
        matches!(error.downcast_ref::<VariableViewportMotionArtifactError>(), Some(VariableViewportMotionArtifactError::InvalidSemanticEvidence(message)) if message.contains("IME preedit"))
    );
    assert!(!path.join("search-motion-evidence.txt").exists());
    Ok(())
}

#[test]
fn actual_original_and_preedit_without_commit_cannot_complete_motion() -> MediaResult {
    let (directory, root) = fixture()?;
    let mut host = StorybookHost::functional_workspace(&root)?;
    host.prepare_input_case(&root)?;
    let path = directory.path().join("media");
    let mut output = MediaOutput::new(&path, &root)?;
    let original = host.input_observed_frame(Stage::Original.input(), |_| Ok(()))?;
    host.expect_document("original before no-commit sequence", &root, Doc::INITIAL)?;
    let id = output.next_stage()?;
    let receipt = original.write_artifact(&host, output.directory(), &id)?;
    output.push(&id, receipt)?;
    host.input_focus_text()?;
    host.input_events(FunctionalRunState::select_all())?;
    let preedit = host.input_observed_frame(Stage::Preedit.input(), |_| Ok(()))?;
    host.expect_document("preedit without commit", &root, Doc::SELECTED)?;
    host.expect_case_disk(&root, ORIGINAL)?;
    let id = output.next_stage()?;
    let receipt = preedit.write_artifact(&host, output.directory(), &id)?;
    output.push(&id, receipt)?;
    let error = output.finish().err().ok_or("missing commit accepted")?;
    assert!(
        matches!(error.downcast_ref::<VariableViewportMotionArtifactError>(), Some(VariableViewportMotionArtifactError::InvalidSemanticEvidence(message)) if message.contains("IME commit"))
    );
    assert!(!path.join("search-motion-evidence.txt").exists());
    Ok(())
}
