use super::{
    TestResult,
    fixture::{A_SLOT, Fixture, TEXT_END},
    root::shift_left,
};
use kle_storybook_host::WorkspaceEffectOutcome;

const FIRST_SELECTION_FOCUS: usize = 2;
const SECOND_SELECTION_FOCUS: usize = 1;

#[test]
fn v2_p1_distinct_selection_frames_share_one_lease_and_root() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = fixture.session()?;
    root.focus()?;
    let log = fixture.provider.effect_log()?;
    log.drain();
    let before = fixture.hosts[A_SLOT].state();
    let disk = fixture.disk()?;
    for focus in [FIRST_SELECTION_FOCUS, SECOND_SELECTION_FOCUS] {
        assert_eq!(root.send(shift_left())?, 1);
        assert!(matches!(log.take(), Some(WorkspaceEffectOutcome::Applied)));
        let mut expected = before.clone();
        expected.selection = katana_language_editor::editing::ByteSelection::new(TEXT_END, focus);
        assert_eq!(fixture.hosts[A_SLOT].state(), expected);
    }
    assert_eq!(fixture.disk()?, disk);
    Ok(())
}

#[test]
#[cfg(all(target_os = "macos", feature = "native-acceptance"))]
fn v2_p2_distinct_copy_frames_use_real_clipboard_and_readback() -> TestResult {
    super::native_copy::run()
}

#[test]
fn v2_n1_same_frame_rejects_second_forward_not_next_frame() -> TestResult {
    let mut fixture = Fixture::new(false)?;
    let mut root = fixture.session()?;
    root.focus()?;
    let frame = root.queue(shift_left())?;
    assert!(matches!(frame.forward_events_once(&mut root.delivery),
        Err(katana_ui_core::egui::text_command_surface::EguiTextCommandSurfaceRootEventBatchForwardError::AlreadyConsumed)));
    assert_eq!(root.delivery.consume()?, 1);
    assert_eq!(root.send(shift_left())?, 1);
    Ok(())
}
