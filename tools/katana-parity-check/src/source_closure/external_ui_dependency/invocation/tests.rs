use super::super::scan_katana_sources;

fn scan(source: &str) -> (usize, Vec<String>) {
    let (edges, unresolved) = scan_katana_sources(&[("src/editor.rs".into(), source.into())]);
    let shortcuts = edges
        .iter()
        .filter(|edge| edge.dependency_symbol == "InputState::consume_shortcut")
        .count();
    (shortcuts, unresolved)
}

fn event_edges(source: &str) -> Vec<(String, String)> {
    let (edges, _) = scan_katana_sources(&[("src/editor.rs".into(), source.into())]);
    edges
        .into_iter()
        .filter(|edge| edge.dependency_symbol == "Event::Paste")
        .map(|edge| (edge.kind, edge.span))
        .collect()
}

#[test]
fn actual_fixed_source_shape_records_input_state_shortcut() {
    let (shortcuts, unresolved) = scan(
        r#"
            use eframe::egui;
            fn command_shortcut_consumed(ctx: &egui::Context, raw_shortcut: &str) -> bool {
                let Some(parsed) = ShortcutKeyOps::parse_shortcut(raw_shortcut) else {
                    return false;
                };
                ctx.input_mut(|i| i.consume_shortcut(&parsed))
            }
        "#,
    );
    assert_eq!(shortcuts, 1);
    assert!(
        unresolved
            .iter()
            .all(|reason| !reason.contains("InputState::consume_shortcut"))
    );
}

#[test]
fn shortcut_closure_keeps_independent_event_seed() {
    let (edges, unresolved) = scan_katana_sources(&[(
        "src/editor.rs".into(),
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { let _ = Event::Paste; i.consume_shortcut(&parsed) }); }".into(),
    )]);
    assert!(
        edges
            .iter()
            .any(|edge| edge.dependency_symbol == "InputState::consume_shortcut")
    );
    assert!(
        edges
            .iter()
            .any(|edge| edge.dependency_symbol == "Event::Paste")
    );
    assert!(
        unresolved
            .iter()
            .all(|reason| !reason.contains("InputState::consume_shortcut"))
    );
}

#[test]
fn actual_fixed_paste_pattern_records_exact_pattern_span() {
    let edges = event_edges(
        "fn run() {\n    match event {\n        egui::Event::Paste(text) => consume(text),\n        _ => {}\n    }\n}",
    );
    assert_eq!(
        edges,
        vec![(
            "event-pattern".into(),
            "katana:src/editor.rs:3:8-3:32".into()
        )]
    );
}

#[test]
fn event_pattern_keeps_unqualified_candidate_and_rejects_other_variants() {
    let edges = event_edges(
        "fn run() {\n    match event {\n        Event::Paste(text) if text.len() > 0 => consume(text),\n        OtherEvent::Paste(text) => consume(text),\n        _ => {}\n    }\n}",
    );
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].0, "event-pattern");
}

#[test]
fn event_pattern_ignores_strings_comments_and_macros() {
    let edges = event_edges(
        r#"
            fn run() {
                let _ = "egui::Event::Paste(text)";
                /* WHY: egui::Event::Paste(text) is not a syntax node here. */
                emit!(egui::Event::Paste(text));
            }
        "#,
    );
    assert!(edges.is_empty());
}

#[test]
fn rejects_shadowed_other_receiver_and_escaped_closure() {
    for source in [
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { let i = other; i.consume_shortcut(&parsed) }); }",
        "fn run(other: &Other) { other.input_mut(|i| i.consume_shortcut(&parsed)); }",
        "fn run(ctx: &egui::Context) { let callback = |i| i.consume_shortcut(&parsed); ctx.input_mut(callback); }",
    ] {
        let (shortcuts, unresolved) = scan(source);
        assert_eq!(shortcuts, 0, "{source}");
        assert!(!unresolved.is_empty(), "{source}");
    }
}

#[test]
fn rejects_pattern_shadowing_and_local_item_body_calls() {
    for source in [
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { let i: Other = other; i.consume_shortcut(&parsed) }); }",
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { let (i,) = (other,); i.consume_shortcut(&parsed) }); }",
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { for i in inputs { i.consume_shortcut(&parsed); } }); }",
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { match value { i => i.consume_shortcut(&parsed) } }); }",
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { if let i = other { i.consume_shortcut(&parsed); } }); }",
        "fn run(ctx: &egui::Context) { ctx.input_mut(|i| { fn fake(i: Other) { i.consume_shortcut(&parsed); } }); }",
    ] {
        let (shortcuts, unresolved) = scan(source);
        assert_eq!(shortcuts, 0, "{source}");
        assert!(!unresolved.is_empty(), "{source}");
    }
}

#[test]
fn rejects_outer_context_rebinding_and_local_context_impl() {
    for source in [
        "fn run(ctx: &egui::Context) { let ctx: Other = other; ctx.input_mut(|i| i.consume_shortcut(&parsed)); }",
        "fn run(ctx: &egui::Context) { let ctx = other; ctx.input_mut(|i| i.consume_shortcut(&parsed)); }",
        "struct Context; impl Context { fn run(&self) { self.input_mut(|i| i.consume_shortcut(&parsed)); } }",
    ] {
        let (shortcuts, unresolved) = scan(source);
        assert_eq!(shortcuts, 0, "{source}");
        assert!(!unresolved.is_empty(), "{source}");
    }
}

#[test]
fn nested_context_import_does_not_type_outer_binding() {
    let (shortcuts, unresolved) = scan(
        "mod nested { use egui::Context; fn inner(ctx: &Context) { ctx.input_mut(|i| i.consume_shortcut(&parsed)); } } fn outer(ctx: &Context) { ctx.input_mut(|i| i.consume_shortcut(&parsed)); }",
    );
    assert_eq!(shortcuts, 1);
    assert!(
        unresolved
            .iter()
            .any(|reason| reason.contains("input_mut receiver is not egui::Context"))
    );
}

#[test]
fn nested_module_local_context_type_does_not_use_parent_import() {
    let (shortcuts, unresolved) = scan(
        "use egui::Context; mod nested { struct Context; fn run(ctx: &Context) { ctx.input_mut(|i| i.consume_shortcut(&parsed)); } }",
    );
    assert_eq!(shortcuts, 0);
    assert!(
        unresolved
            .iter()
            .any(|reason| reason.contains("input_mut receiver is not egui::Context"))
    );
}

#[test]
fn local_context_types_exclude_same_scope_import_alias() {
    for source in [
        "use egui::Context; struct Context; fn run(ctx: &Context) { ctx.input_mut(|i| i.consume_shortcut(&parsed)); }",
        "use egui::Context; type Context = Other; fn run(ctx: &Context) { ctx.input_mut(|i| i.consume_shortcut(&parsed)); }",
    ] {
        let (shortcuts, unresolved) = scan(source);
        assert_eq!(shortcuts, 0, "{source}");
        assert!(
            unresolved
                .iter()
                .any(|reason| reason.contains("input_mut receiver is not egui::Context")),
            "{source}"
        );
    }
}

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
    let (_, reasons) = scan(input);
    assert!(reasons.iter().any(
        |reason| reason == "macro expansion unresolved for emit: katana:src/editor.rs:2:4-2:15"
    ));
    assert!(reasons.iter().any(|reason|
        reason == "dynamic call target unresolved: katana:src/editor.rs:3:4-3:17"));
}

#[test]
fn qualified_calls_keep_exact_call_and_function_syntax() -> Result<(), String> {
    let source = "mod editor { fn render(buffer: &mut String) { let _ = egui::TextEdit::multiline(buffer); let _ = TextEdit::multiline(buffer); let _ = mock::egui::TextEdit::multiline(buffer); } }";
    let anchors = super::qualified_call_anchors("src/editor.rs", source)?;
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
    let anchors = super::qualified_call_anchors("src/editor.rs", source)?;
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
