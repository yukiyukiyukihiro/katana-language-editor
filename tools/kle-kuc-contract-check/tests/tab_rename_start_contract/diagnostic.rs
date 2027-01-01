use std::sync::{Arc, Mutex};

use super::support;
use katana_ui_core::egui::text_command_surface::TabStripGroupTarget;

#[test]
fn rename_text_and_one_notification_survive_equivalent_re_lease() -> Result<(), String> {
    let mut no_re_lease = run_case()?;
    assert_same_pass_ax_change(&no_re_lease.ax_value, "Group!")?;
    assert_zero_after_raw_edit(&no_re_lease.renames)?;
    let retained = support::frame(&no_re_lease.context, &mut no_re_lease.root, Vec::new())?;
    assert_same_pass_ax_change(&support::editor_value(&retained), "Group!")?;
    assert_rename_proposals(&no_re_lease.renames, 1, Some("Group!"))?;

    let mut re_lease = run_case()?;
    assert_same_pass_ax_change(&re_lease.ax_value, "Group!")?;
    assert_zero_after_raw_edit(&re_lease.renames)?;
    re_lease
        .root
        .synchronize_with_lease(support::lease(2, re_lease.port)?)
        .map_err(|error| format!("diagnostic re-lease after edit: {error:?}"))?;
    let rebound = support::frame(&re_lease.context, &mut re_lease.root, Vec::new())?;
    assert_same_pass_ax_change(&support::editor_value(&rebound), "Group!")?;
    assert_rename_proposals(&re_lease.renames, 1, Some("Group!"))?;
    support::frame(&re_lease.context, &mut re_lease.root, Vec::new())?;
    assert_rename_proposals(&re_lease.renames, 1, Some("Group!"))
}

struct Case {
    context: egui::Context,
    root: katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceHostRoot,
    port: support::RecordingPort,
    ax_value: Option<String>,
    renames: support::RenameTrace,
}

fn run_case() -> Result<Case, String> {
    let starts = Arc::new(Mutex::new(Vec::new()));
    let renames = Arc::new(Mutex::new(Vec::new()));
    let port = support::RecordingPort {
        starts,
        renames: Arc::clone(&renames),
    };
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut root = support::root(port.clone())?;
    for _ in 0..2 {
        support::frame(&context, &mut root, Vec::new())?;
    }
    let edited = support::frame(&context, &mut root, vec![egui::Event::Text("!".to_owned())])?;
    if edited.platform_output.num_completed_passes != 1
        || !edited.platform_output.request_discard_reasons.is_empty()
    {
        return Err("diagnostic must observe one retained raw-input pass".into());
    }
    Ok(Case {
        context,
        root,
        port,
        ax_value: support::editor_value(&edited),
        renames,
    })
}

fn assert_same_pass_ax_change(value: &Option<String>, expected: &str) -> Result<(), String> {
    if value.as_deref() == Some(expected) {
        Ok(())
    } else {
        Err(format!("same-pass AX change was not observed: {value:?}"))
    }
}

fn assert_zero_after_raw_edit(renames: &support::RenameTrace) -> Result<(), String> {
    let renames = renames
        .lock()
        .map_err(|_| "diagnostic rename trace is poisoned".to_owned())?;
    assert!(
        renames.is_empty(),
        "RenameGroup arrived during raw edit: {renames:?}"
    );
    Ok(())
}

fn assert_rename_proposals(
    renames: &support::RenameTrace,
    expected_count: usize,
    expected_name: Option<&str>,
) -> Result<(), String> {
    let renames = renames
        .lock()
        .map_err(|_| "diagnostic rename trace is poisoned".to_owned())?;
    assert_eq!(
        renames.len(),
        expected_count,
        "RenameGroup trace: {renames:?}"
    );
    if let Some(expected_name) = expected_name {
        assert_eq!(renames[0].0, TabStripGroupTarget::from_opaque_bytes(b"g"));
        assert_eq!(renames[0].1, expected_name);
    }
    Ok(())
}
