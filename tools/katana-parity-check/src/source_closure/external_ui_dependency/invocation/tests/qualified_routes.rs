use super::super::scan_katana_sources;

#[test]
fn fixed_non_shortcut_callbacks_require_exact_source_bytes() -> Result<(), String> {
    use crate::source_closure::fixed_reference::{SdkSourceRoot, fixed_reference_root};
    let sdk = SdkSourceRoot::open(fixed_reference_root()?)?;
    for path in [
        "crates/katana-ui/src/views/panels/editor/paste.rs",
        "crates/katana-ui/src/views/diff_viewer/split_scroll.rs",
        "crates/katana-ui/src/settings/tabs/shortcuts/key_events.rs",
    ] {
        let text = String::from_utf8(sdk.read(path)?).map_err(|error| error.to_string())?;
        let (edges, reasons) = scan_katana_sources(&[(path.into(), text.clone())]);
        assert!(
            !edges
                .iter()
                .any(|edge| edge.dependency_symbol == "InputState::consume_shortcut")
        );
        assert!(
            !reasons
                .iter()
                .any(|reason| reason.contains("input_mut") && reason.contains(path))
        );
        let (_, changed) = scan_katana_sources(&[(path.into(), format!("{text}\n"))]);
        assert!(
            changed
                .iter()
                .any(|reason| reason.contains("input_mut") && reason.contains(path))
        );
    }
    Ok(())
}

#[test]
fn macro_and_dynamic_invocations_keep_their_exact_source_spans() {
    let input = "fn run() {\n    emit!(call);\n    (produce())();\n}";
    let (_, reasons) = scan_katana_sources(&[("src/editor.rs".into(), input.into())]);
    assert!(reasons.iter().any(
        |reason| reason == "macro expansion unresolved for emit: katana:src/editor.rs:2:4-2:15"
    ));
    assert!(reasons.iter().any(|reason|
        reason == "dynamic call target unresolved: katana:src/editor.rs:3:4-3:17"));
}

#[test]
fn qualified_calls_keep_exact_call_and_function_syntax() -> Result<(), String> {
    let source = "mod editor { fn render(buffer: &mut String) { let _ = egui::TextEdit::multiline(buffer); let _ = TextEdit::multiline(buffer); let _ = mock::egui::TextEdit::multiline(buffer); } }";
    let anchors = super::super::qualified_call_anchors("src/editor.rs", source)?;
    assert_eq!(anchors.len(), 1);
    let anchor = &anchors[0];
    assert_eq!(anchor.name, "TextEdit::multiline");
    assert_eq!(anchor.syntax.raw, "egui::TextEdit::multiline(buffer)");
    assert_eq!(anchor.owner_paths, vec![vec!["editor", "render"]]);
    let owner = anchor.ancestors.last().ok_or("missing function syntax")?;
    assert_eq!(owner.name.as_deref(), Some("render"));
    assert!(owner.evidence.raw.starts_with("fn render("));
    Ok(())
}

#[test]
fn qualified_text_edit_show_requires_the_egui_constructor_and_live_binding() -> Result<(), String> {
    let source = r#"fn render() {
        let live = egui::TextEdit::multiline(buffer).id(id);
        live.show(ui);
        let unrelated = mock::egui::TextEdit::multiline(buffer);
        unrelated.show(ui);
        let live = unrelated;
        live.show(ui);
    }"#;
    let anchors = super::super::qualified_call_anchors("src/editor.rs", source)?;
    let mut calls = anchors
        .iter()
        .filter(|anchor| anchor.name == "TextEdit::show");
    assert_eq!(
        calls.next().map(|anchor| anchor.syntax.raw.as_str()),
        Some("live.show(ui)")
    );
    assert!(calls.next().is_none());
    Ok(())
}
