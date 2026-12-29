pub(super) const EDITOR_INPUT_LINES: &[(usize, &str)] = &[
    (14, "buffer: &mut String,"),
    (38, "let editable = !doc.is_reference;"),
    (51, "let text_edit = egui::TextEdit::multiline(buffer)"),
    (53, ".interactive(editable)"),
    (66, "let text_output = text_edit.show(ui);"),
    (67, "let response = text_output.response;"),
    (164, "let text_changed = response.changed();"),
];
