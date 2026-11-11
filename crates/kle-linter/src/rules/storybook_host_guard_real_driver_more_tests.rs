#[test]
fn macro_definitions_unknown_macros_and_hidden_shadow_are_rejected() -> syn::Result<()> {
    for extra in [
        "macro_rules! opaque { () => { struct FakeRoot; }; }",
        "opaque_root!();",
        "fn hidden() { assert!({ let surface = opaque_ui(); surface.label(\"local\"); true }); }",
        "use evil::assert; fn hidden() { assert!(true); }",
        "use evil as std; fn hidden() { std::assert!(true); }",
        "fn hidden() { assert!({ struct EguiTextCommandSurfaceHostRoot; true }); }",
        "#[opaque_root] fn hidden() {}",
        "#[cfg_attr(test, opaque_root)] fn hidden() {}",
    ] {
        rejected(&format!("{}\n{extra}", real_render()))?;
    }
    Ok(())
}

#[test]
fn macro_expression_cannot_hide_root_receiver_shadow() -> syn::Result<()> {
    let extra = r#"
fn hidden(context: &egui::Context, root: &mut EguiTextCommandSurfaceHostRoot) {
    assert!({
        let root = opaque_root();
        let mut frame = None;
        context.run_ui(Default::default(), |outer| {
            egui::CentralPanel::default().show(outer, |inner| frame = Some(root.show(inner)));
        });
        true
    });
}
"#;
    rejected(&format!("{}\n{extra}", real_render()))
}

#[test]
fn ax_label_requires_ast_origin_not_a_familiar_receiver_name() -> syn::Result<()> {
    for (from, to) in [
        (
            "fn last_visible_gutter_button(",
            "fn last_visible_gutter_button<TreeUpdate>(",
        ),
        (
            "let label = node.label()",
            "let node = opaque_ui(); let label = node.label()",
        ),
    ] {
        let source = changed_render(from, to);
        rejected(&source)?;
    }
    let source = changed_render(
        "|(_, node)| {\n            if node.role()",
        "|(_, node)| {\n            let node = opaque_ui();\n            if node.role()",
    );
    rejected(&source)
}

#[test]
fn ax_label_provenance_tracks_typed_tree_update_filter_patterns() -> syn::Result<()> {
    for name in ["inline_root.rs", "root_close.rs"] {
        let source = ROOT_FILES
            .iter()
            .find(|(candidate, _)| *candidate == name)
            .map(|(_, source)| *source)
            .ok_or_else(|| syn::Error::new(proc_macro2::Span::call_site(), "missing root source"))?;
        assert!(scan(name, source)?.is_empty(), "{name}");
    }
    Ok(())
}

#[test]
fn ax_label_comparison_does_not_propagate_from_fake_tree_receivers() -> syn::Result<()> {
    let source = ROOT_FILES
        .iter()
        .find(|(name, _)| *name == "inline_root.rs")
        .map(|(_, source)| *source)
        .ok_or_else(|| syn::Error::new(proc_macro2::Span::call_site(), "missing root source"))?;
    assert!(scan("inline_root.rs", source)?.is_empty());
    for (from, to) in [
        (
            "fn assert_editor_in_tree(\n    tree: &egui::accesskit::TreeUpdate,",
            "fn assert_editor_in_tree(\n    tree: &FakeTree,",
        ),
        (
            "let editors = tree\n        .nodes",
            "let editors = tree\n        .children",
        ),
    ] {
        assert_eq!(source.matches(from).count(), 1);
        let mutated = source.replacen(from, to, 1);
        let findings = scan("mutated_inline_root.rs", &mutated)?;
        assert!(!findings.is_empty(), "mutation passed: {to}");
    }
    Ok(())
}

#[test]
fn canonical_root_context_and_ui_binding_names_are_not_policy_keys() -> syn::Result<()> {
    let source = real_render()
        .replace("root: &mut", "retained: &mut")
        .replace("root.show(ui)", "retained.show(surface)")
        .replace("context: &egui::Context", "driver: &egui::Context")
        .replace("context.run_ui", "driver.run_ui")
        .replace("|ui|", "|surface|")
        .replace(".show(ui,", ".show(surface,");
    assert!(scan("renamed.rs", &source)?.is_empty());
    Ok(())
}

#[test]
fn canonical_root_type_alias_is_resolved_on_the_actual_render_source() -> syn::Result<()> {
    let source = real_render()
        .replacen(
            "EguiTextCommandSurfaceHostRoot,",
            "EguiTextCommandSurfaceHostRoot as Retained,",
            1,
        )
        .replace(
            "root: &mut EguiTextCommandSurfaceHostRoot,",
            "root: &mut Retained,",
        );
    assert!(scan("alias.rs", &source)?.is_empty());
    Ok(())
}

#[test]
fn value_binding_names_do_not_disable_type_or_method_guards() -> syn::Result<()> {
    let source = "#![cfg(test)]\nfn drive(frame: usize, label: &str) { let _ = (frame, label); }";
    assert!(scan("values.rs", source)?.is_empty());
    for source in [
        "#![cfg(test)]\nfn drive(frame: usize) { let _: egui::Frame; let _ = frame; }",
        "#![cfg(test)]\nfn drive(label: UnknownUi) { label.label(\"local\"); }",
    ] {
        rejected(source)?;
    }
    Ok(())
}

#[test]
fn closed_observation_surface_rejects_widgets_unknown_buttons_and_arbitrary_roots()
-> syn::Result<()> {
    for extra in [
        "fn forbidden() { let _ = egui::Label::new(\"not AX observation\"); }",
        "fn forbidden() { let _ = egui::TextInput::new(\"not AX observation\"); }",
        "fn forbidden() { let _ = egui::PointerButton::Extra; }",
        "fn forbidden(root: &EguiTextCommandSurfaceHostRoot) { root.show(); }",
    ] {
        rejected(&format!("{}\n{extra}", real_render()))?;
    }
    Ok(())
}

#[test]
fn shared_driver_path_does_not_open_other_rendering_paths() -> syn::Result<()> {
    for extra in [
        "use crate::other::render;",
        "use crate::search_navigation::rendered_root_tests::support::render::Rasterizer;",
        "use crate::search_navigation::rendered_root_tests::support::render; fn f() { render::rasterize(); }",
    ] {
        rejected(&format!("#![cfg(test)]\n{extra}"))?;
    }
    Ok(())
}
