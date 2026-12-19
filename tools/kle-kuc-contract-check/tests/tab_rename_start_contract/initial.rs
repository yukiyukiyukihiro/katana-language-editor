use std::sync::{Arc, Mutex};

use super::support;
use katana_ui_core::egui::text_command_surface::{TabStripCorrelation, TabStripGroupTarget};

const GROUP_ID: &[u8] = b"g";
const CORRELATION: &[u8] = b"tab-rename-start-diagnostic";
const FRAME_COUNT: usize = 8;

#[test]
fn diagnostic_initial_rename_start_without_per_frame_re_lease() -> Result<(), String> {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let port = support::RecordingPort {
        starts: Arc::clone(&starts),
        renames: Arc::new(Mutex::new(Vec::new())),
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = support::root(port)?;
    let initial = support::frame(&context, &mut root, Vec::new())?;
    assert_focused_editor(&initial)?;
    for _ in 1..FRAME_COUNT {
        support::frame(&context, &mut root, Vec::new())?;
    }
    assert_one_initial_start(&starts)
}

#[test]
fn diagnostic_initial_rename_start_with_stable_per_frame_re_lease() -> Result<(), String> {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let renames = Arc::new(Mutex::new(Vec::new()));
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = support::root(support::RecordingPort {
        starts: Arc::clone(&starts),
        renames: Arc::clone(&renames),
    })?;
    for frame_number in 0..FRAME_COUNT {
        if frame_number != 0 {
            root.synchronize_with_lease(support::lease(
                frame_number as u64 + 1,
                support::RecordingPort {
                    starts: Arc::clone(&starts),
                    renames: Arc::clone(&renames),
                },
            )?)
            .map_err(|error| format!("synchronize diagnostic lease: {error:?}"))?;
        }
        let output = support::frame(&context, &mut root, Vec::new())?;
        if frame_number == 0 {
            assert_focused_editor(&output)?;
        }
    }
    assert_one_initial_start(&starts)
}

fn assert_one_initial_start(starts: &support::StartTrace) -> Result<(), String> {
    let starts = starts
        .lock()
        .map_err(|_| "diagnostic recording port is poisoned".to_owned())?;
    assert_eq!(starts.len(), 1, "diagnostic start trace: {starts:?}");
    assert_eq!(
        starts[0].0,
        TabStripGroupTarget::from_opaque_bytes(GROUP_ID)
    );
    assert_eq!(
        starts[0].1,
        TabStripCorrelation::from_opaque_bytes(CORRELATION)
    );
    Ok(())
}

fn assert_focused_editor(output: &egui::FullOutput) -> Result<(), String> {
    let update = output
        .platform_output
        .accesskit_update
        .as_ref()
        .ok_or_else(|| "diagnostic frame did not produce AccessKit output".to_owned())?;
    let focused = update
        .nodes
        .iter()
        .find(|(id, _)| *id == update.focus)
        .map(|(_, node)| node);
    if focused.is_some_and(|node| {
        node.role() == egui::accesskit::Role::TextInput && node.label() == Some("Group name")
    }) {
        Ok(())
    } else {
        Err("diagnostic frame did not focus the editor AX node".to_owned())
    }
}
