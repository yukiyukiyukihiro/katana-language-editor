use super::super::*;
use super::Editor;
use super::driver;
use super::fixtures;
use katana_ui_core::egui::text_command_surface::{KucUiSelectionObservation, KucUiSelectionPhase};
use std::fs;

#[test]
fn successful_artifact_input_returns_committed_frame_and_restorable_snapshot() -> TestResult {
    let mut fixture = fixtures::Prepared::new("変更前⭐️")?;
    let mut observations = 0;
    let mut observer = |observation: KucUiSelectionObservation| {
        observations += 1;
        assert_eq!(observation.phase(), KucUiSelectionPhase::BeforeInput);
        if observations == 1 {
            assert_eq!(fixture.host.state(), fixture.before);
            assert_eq!(observation.snapshot(), Some(&fixture.initial));
        }
        Ok::<(), &'static str>(())
    };
    let passes = driver::run(
        &fixture.context,
        &mut fixture.editor,
        fixture.directory.path(),
        "success",
        fixtures::input("日本語⭐️"),
        &mut observer,
    );
    assert_eq!(observations, passes.len());
    let frame = committed_frame(passes)?;
    verify_host(&fixture.host, &fixture.before)?;
    verify_files(fixture.directory.path())?;
    restore(&mut fixture.editor, &frame)?;
    Ok(())
}

fn committed_frame<ProviderError: std::fmt::Debug>(
    passes: Vec<driver::Pass<ProviderError>>,
) -> TestResult<katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame> {
    let mut committed = Vec::new();
    for pass in passes {
        assert!(pass.dispatched);
        let stage_id = pass.stage_id;
        let (frame, artifact, receipt) = pass.result.map_err(|error| format!("{error:?}"))?;
        assert_eq!(artifact.stage_id(), stage_id);
        assert!(receipt.consumed_once());
        if frame.ui_selection_after_input().snapshot().is_some() {
            assert_eq!(
                frame.ui_selection_after_input().phase(),
                KucUiSelectionPhase::AfterInput
            );
            committed.push(frame);
        }
    }
    assert_eq!(committed.len(), 1);
    committed
        .pop()
        .ok_or_else(|| "committed frame missing".into())
}

fn verify_host(
    host: &FunctionalEditorHost,
    before: &kle_storybook_host::DocumentState,
) -> TestResult {
    let after = host.state();
    assert_eq!(after.text, "日本語⭐️");
    assert_eq!(after.revision, before.revision + 1);
    Ok(())
}

fn verify_files(directory: &std::path::Path) -> TestResult {
    let entries = fs::read_dir(directory)?.collect::<Result<Vec<_>, _>>()?;
    let png = entries
        .iter()
        .find(|entry| entry.path().extension().is_some_and(|ext| ext == "png"))
        .ok_or("PNG artifact missing")?;
    let json = entries
        .iter()
        .find(|entry| entry.path().extension().is_some_and(|ext| ext == "json"))
        .ok_or("JSON artifact missing")?;
    assert!(fs::read(png.path())?.starts_with(b"\x89PNG\r\n\x1a\n"));
    serde_json::from_slice::<serde_json::Value>(&fs::read(json.path())?)?;
    Ok(())
}

fn restore(
    editor: &mut Editor,
    frame: &katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRootFrame,
) -> TestResult {
    let snapshot = frame
        .ui_selection_after_input()
        .snapshot()
        .ok_or("committed snapshot absent")?;
    editor
        .restore_ui_selection_once(&snapshot.restore_request())
        .map_err(fixtures::debug_error)?;
    Ok(())
}
