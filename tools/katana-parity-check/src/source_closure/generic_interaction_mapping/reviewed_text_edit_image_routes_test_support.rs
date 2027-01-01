use super::{IMAGE_BRANCH_LINE, IMAGE_DISPATCH_LINE, verify_dispatch_and_precedence};

pub(super) fn text_update_cannot_precede_the_image_routes_or_reuse_their_dispatch() {
    let branches = r#"if editable && clipboard_image_paste_intercepted {
        *action = AppAction::IngestClipboardImage;
    } else if editable && should_ingest_clipboard_image {
        if text_changed {
            *cursor_range_out = previous_cursor_range;
        }
        *action = AppAction::IngestClipboardImage;
    } else if text_changed {
        *action = AppAction::UpdateBuffer(buffer.clone());"#;
    let image_dispatch =
        "AppAction::IngestClipboardImage => self.handle_action_ingest_clipboard_image(),";
    let editor = format!("{}{branches}", "\n".repeat(IMAGE_BRANCH_LINE - 1));
    let dispatch = format!("{}{image_dispatch}", "\n".repeat(IMAGE_DISPATCH_LINE - 1));
    assert!(verify_dispatch_and_precedence(&editor, &dispatch).is_ok());
    let changed_editor = editor.replacen(
        "editable && clipboard_image_paste_intercepted",
        "text_changed",
        1,
    );
    let changed_dispatch = dispatch.replace(
        "handle_action_ingest_clipboard_image()",
        "handle_update_buffer()",
    );
    assert!(verify_dispatch_and_precedence(&changed_editor, &dispatch).is_err());
    assert!(verify_dispatch_and_precedence(&editor, &changed_dispatch).is_err());
}
