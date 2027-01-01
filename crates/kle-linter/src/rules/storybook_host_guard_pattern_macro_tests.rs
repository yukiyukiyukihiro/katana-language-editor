use super::{rejected, scan};

#[test]
fn unknown_target_regressions_use_only_the_exact_public_kuc_data_type() -> syn::Result<()> {
    let source = "#![cfg(test)]\nuse katana_ui_core::egui::text_command_surface::TabStripGroupTarget as Target; fn f() { let _ = Target::from_opaque_bytes(b\"unknown\"); }";
    assert!(scan("target.rs", source)?.is_empty());
    for source in [
        "use katana_ui_core::egui::text_command_surface::OtherTarget;",
        "use katana_ui_core::egui::text_command_surface::TabStripGroupTarget as Target; fn f() { Target::render(); }",
    ] {
        rejected(&format!("#![cfg(test)]\n{source}"))?;
    }
    Ok(())
}

#[test]
fn standard_matches_patterns_and_guards_are_traversed() -> syn::Result<()> {
    for body in [
        "matches!(value, Some(_) | None)",
        "std::matches!(value, Some(number) if number > 0,)",
        "matches!(value, | Some(number) if number > 0)",
    ] {
        let source = format!("#![cfg(test)]\nfn check(value: Option<u8>) {{ let _ = {body}; }}");
        assert!(scan("matches.rs", &source)?.is_empty());
    }
    Ok(())
}

#[test]
fn matches_cannot_hide_ui_in_values_guards_or_patterns() -> syn::Result<()> {
    for body in [
        "matches!({ ui.button(\"local\"); value }, _)",
        "matches!(value, _ if { ui.button(\"local\"); true })",
        "matches!(value, egui::Button { .. })",
        "matches!(value, Some(x) if)",
    ] {
        rejected(&format!(
            "#![cfg(test)]\nfn check(value: Option<u8>, ui: UnknownUi) {{ let _ = {body}; }}"
        ))?;
    }
    Ok(())
}

#[test]
fn matches_rejects_import_value_and_std_shadowing() -> syn::Result<()> {
    for source in [
        "use evil::matches; fn f(value: u8) { let _ = matches!(value, _); }",
        "fn f(matches: usize) { let _ = matches!(matches, _); }",
        "use evil as std; fn f(value: u8) { let _ = std::matches!(value, _); }",
    ] {
        rejected(&format!("#![cfg(test)]\n{source}"))?;
    }
    Ok(())
}

#[test]
fn matches_guard_cannot_shadow_an_observed_ax_node() -> syn::Result<()> {
    rejected(
        r#"#![cfg(test)]
fn observe(tree: &egui::accesskit::TreeUpdate) {
    tree.nodes.iter().any(|(_, node)| matches!(Some(()), _ if {
        let node = opaque_ui();
        node.label().is_some()
    }));
}
"#,
    )
}

#[test]
fn only_unshadowed_standard_clone_copy_on_unit_enums_is_transparent() -> syn::Result<()> {
    let source = "#![cfg(test)]\n#[derive(Clone, Copy)] enum Command { First, Last }";
    assert!(scan("unit_enum.rs", source)?.is_empty());
    for item in [
        "#[derive(Clone, Copy)] struct Command;",
        "#[derive(Clone, Copy)] enum Command { Value(()) }",
        "use evil::Clone; #[derive(Clone, Copy)] enum Command { First }",
        "#[derive(evil::Clone)] enum Command { First }",
        "#[derive(Debug)] enum Command { First }",
        "#[derive(Clone, Copy)] enum Command { First = 0 }",
        "#[cfg(any())] #[derive(Clone, Copy)] enum Command { First }",
        "#[derive(Clone, Copy)] #[cfg(test)] enum Command { First }",
        "#[derive(Clone, Copy)] enum Command { #[cfg(any())] First, Last }",
    ] {
        rejected(&format!("#![cfg(test)]\n{item}"))?;
    }
    Ok(())
}
