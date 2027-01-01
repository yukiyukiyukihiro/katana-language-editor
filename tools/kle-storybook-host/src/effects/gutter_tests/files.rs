use super::*;
use katana_ui_core::text_surface::{
    TextSurfaceScrollRequestAcknowledgement, TextSurfaceScrollRequestToken,
};

#[test]
fn dirty_file_gutter_ack_and_unknown_reply_preserve_real_file_bytes() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    std::fs::write(&path, "a\nb\n")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    edit(&host)?;
    let before = host.state();
    let bytes = std::fs::read(&path)?;
    fixture::consume(&host, batch(vec![gutter(1)]))?;
    let request = pending(&host)?;
    fixture::consume(&host, batch(vec![ack(request.token)]))?;
    fixture::consume(
        &host,
        batch(vec![ack(TextSurfaceScrollRequestToken::new("unknown"))]),
    )?;
    assert_eq!(host.state(), before);
    assert_eq!(std::fs::read(&path)?, bytes);
    assert!(host.state().dirty);
    assert_eq!(host.shared().borrow().pending_save_revision, None);
    Ok(())
}

#[test]
fn gutter_and_ack_preserve_a_real_external_change_rejection_notice() -> TestResult {
    let directory = tempfile::tempdir()?;
    let path = directory.path().join("document.md");
    std::fs::write(&path, "a\nb\n")?;
    let host = FunctionalEditorHost::with_file(&path, false)?;
    edit(&host)?;
    std::fs::write(&path, "foreign bytes")?;
    let mut save = batch(Vec::new());
    save.toolbar.push(command("save"));
    fixture::consume(&host, save)?;
    let notice = host.last_effect_error().ok_or("missing save rejection")?;
    let before = host.state();
    fixture::consume(&host, batch(vec![gutter(1)]))?;
    fixture::consume(&host, batch(vec![ack(pending(&host)?.token)]))?;
    assert_eq!(host.state(), before);
    assert_eq!(host.last_effect_error(), Some(notice));
    assert_eq!(std::fs::read(&path)?, b"foreign bytes");
    Ok(())
}

fn edit(host: &FunctionalEditorHost) -> TestResult {
    apply(
        host,
        batch(vec![
            TextSurfaceEvent::TextArea(TextAreaEvent::Change("dirty\ntext\n".into())),
            TextSurfaceEvent::SelectionChanged {
                selection_start: 0,
                selection_end: 0,
            },
        ]),
    )?;
    Ok(())
}

fn ack(token: TextSurfaceScrollRequestToken) -> TextSurfaceEvent {
    const ACK_SCROLL_Y: i32 = 42;
    TextSurfaceEvent::ScrollRequestAcknowledged(TextSurfaceScrollRequestAcknowledgement {
        token,
        target_bounds: None,
        scroll_x: 0,
        scroll_y: ACK_SCROLL_Y,
    })
}
