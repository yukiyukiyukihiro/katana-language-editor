use super::{
    InputFailure, MediaOutput, MediaResult, ORIGINAL, Stage, StorybookHost, index::CapturedStage,
};

pub(super) fn capture_stage(
    host: &mut StorybookHost,
    output: &mut MediaOutput,
    root: &std::path::Path,
    stage: Stage,
    previous: Option<(u32, u32)>,
) -> MediaResult<CapturedStage> {
    if matches!(stage, Stage::Selected) {
        host.input_focus_text()?;
    }

    let input_frame = host.input_observed_frame(stage.input(), |_| Ok(()))?;
    expect_stage(host, root, stage, false)?;
    let dimensions = input_frame.dimensions();
    verify_resize(stage, dimensions, previous)?;
    let input_stage = write_frame(host, output, input_frame)?;

    let settled_frame = host.input_observed_frame(stage.settled_input(), |_| Ok(()))?;
    expect_stage(host, root, stage, true)?;
    if settled_frame.dimensions() != dimensions {
        return Err(InputFailure::Observation("settled frame changed viewport dimensions").into());
    }
    let settled_stage = write_frame(host, output, settled_frame)?;
    Ok(CapturedStage {
        semantic_stage: stage.semantic_name(),
        input_stage,
        settled_stage,
        dimensions,
    })
}

fn verify_resize(
    stage: Stage,
    dimensions: (u32, u32),
    previous: Option<(u32, u32)>,
) -> MediaResult {
    if matches!(stage, Stage::Resize) && previous == Some(dimensions) {
        return Err(
            InputFailure::Observation("resize did not change actual root dimensions").into(),
        );
    }
    Ok(())
}

fn expect_stage(
    host: &mut StorybookHost,
    root: &std::path::Path,
    stage: Stage,
    settled: bool,
) -> MediaResult {
    host.expect_document(stage.label(settled), root, stage.expected())?;
    host.expect_case_disk(root, ORIGINAL)?;
    Ok(())
}

fn write_frame(
    host: &StorybookHost,
    output: &mut MediaOutput,
    frame: crate::functional_input::ObservedFrame<()>,
) -> MediaResult<String> {
    let id = output.next_stage()?;
    let receipt = frame.write_artifact(host, output.directory(), &id)?;
    output.push(&id, receipt)?;
    Ok(id)
}
