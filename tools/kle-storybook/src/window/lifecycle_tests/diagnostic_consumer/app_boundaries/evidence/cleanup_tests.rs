use super::super::FailureResultExt;
use super::{FrameEvidence, TestResult};

#[test]
fn missing_accesskit_keeps_original_error_with_real_texture_delta_unit() -> TestResult {
    let context = egui::Context::default();
    let output = textured_frame(&context);
    let error = FrameEvidence::take(output).require_failure("missing AccessKit update")?;
    assert_eq!(error.to_string(), "AccessKit update missing");
    Ok(())
}

#[test]
fn real_accesskit_nodes_survive_headless_texture_cleanup_unit() -> TestResult {
    let context = egui::Context::default();
    context.enable_accesskit();
    let output = textured_frame(&context);
    let evidence = FrameEvidence::take(output)?;
    assert!(!evidence.nodes.is_empty());
    Ok(())
}

fn textured_frame(context: &egui::Context) -> egui::FullOutput {
    let texture = context.load_texture(
        "headless-output-cleanup-regression",
        egui::ColorImage::filled([1, 1], egui::Color32::WHITE),
        egui::TextureOptions::NEAREST,
    );
    let output = context.run_ui(egui::RawInput::default(), |_| {});
    drop(texture);
    assert!(!output.textures_delta.is_empty());
    output
}
