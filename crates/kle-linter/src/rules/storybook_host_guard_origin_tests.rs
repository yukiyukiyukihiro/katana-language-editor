use super::scan_host_source;
use std::io;

const CANONICAL: &str = "katana_ui_core::egui::text_surface::TextSurfaceAnnotationPaint";
const UI_STATE_CANONICAL: &str = "katana_ui_core::render_model::UiStateId";

#[path = "storybook_host_guard_dialog_tests.rs"]
mod dialog_tests;

fn assert_rejected(source: &str, expected: &str) -> io::Result<()> {
    let (_, violations) = scan_host_source(source)?;
    assert!(
        violations.iter().any(|violation| {
            violation.rule == "storybook-host-ui-duplication"
                && violation.message.contains(expected)
        }),
        "expected matching violation for {expected:?}; got {violations:?}"
    );
    Ok(())
}

#[test]
fn canonical_dto_import_alias_full_path_and_vec_are_allowed() -> io::Result<()> {
    for source in [
        format!("use {CANONICAL}; fn f() {{ let _ = TextSurfaceAnnotationPaint::new(1, 2); }}"),
        format!(
            "use {CANONICAL} as Data; fn f() {{ let _: Vec<Data> = Vec::new(); let _ = Data::new(1, 2); }}"
        ),
        format!(
            "fn f() {{ let _: Vec<{CANONICAL}> = Vec::new(); let _ = {CANONICAL}::new(1, 2); }}"
        ),
        "struct State; fn identity(value: State) -> State { value }".to_owned(),
    ] {
        let (_, violations) = scan_host_source(&source)?;
        assert!(
            violations.is_empty(),
            "unexpected violations: {violations:?}"
        );
    }
    Ok(())
}

#[test]
fn canonical_ui_state_id_path_and_unambiguous_alias_are_allowed() -> io::Result<()> {
    for source in [
        format!("use {UI_STATE_CANONICAL}; fn f() {{ let _ = UiStateId::new(\"doc\"); }}"),
        format!("fn f() {{ let _: Vec<{UI_STATE_CANONICAL}> = Vec::new(); }}"),
        format!("use {UI_STATE_CANONICAL} as StateId; fn f() {{ let _ = StateId::new(\"doc\"); }}"),
    ] {
        let (_, violations) = scan_host_source(&source)?;
        assert!(
            violations.is_empty(),
            "unexpected violations: {violations:?}"
        );
    }
    Ok(())
}

#[test]
fn ui_state_id_exception_requires_exact_proven_origin() -> io::Result<()> {
    assert_rejected("use katana_ui_core::render_model::Other;", "render_model")?;
    assert_rejected(
        "use katana_ui_core::render_model::DifferentUiStateId;",
        "render_model",
    )?;
    assert_rejected("use other_crate::render_model::UiStateId;", "render_model")?;
    assert_rejected("use katana_ui_core::render_model::*;", "render_model")?;
    assert_rejected(
        &format!(
            "use {UI_STATE_CANONICAL} as StateId; use fake::StateId; fn f() {{ let _ = StateId::new(\"doc\"); }}"
        ),
        "StateId",
    )?;
    assert_rejected(
        &format!("use {UI_STATE_CANONICAL}; use mystery::*;"),
        "render_model",
    )?;
    assert_rejected(
        &format!("mod katana_ui_core {{}} fn f() {{ let _: {UI_STATE_CANONICAL} = todo!(); }}"),
        "katana_ui_core",
    )
}

#[test]
fn canonical_import_alias_shadowed_by_generic_is_rejected() -> io::Result<()> {
    assert_rejected(
        &format!("use {CANONICAL} as Data; fn f<Data>() {{ let _ = Data::new(1, 2); }}"),
        "Data",
    )
}

#[test]
fn local_same_name_type_and_fake_external_dto_are_rejected() -> io::Result<()> {
    assert_rejected(
        "struct TextSurfaceAnnotationPaint;",
        "TextSurfaceAnnotationPaint",
    )?;
    assert_rejected(
        "type TextSurfaceAnnotationPaint = ();",
        "TextSurfaceAnnotationPaint",
    )?;
    assert_rejected(
        "union TextSurfaceAnnotationPaint { value: u8 }",
        "TextSurfaceAnnotationPaint",
    )?;
    assert_rejected(
        "use other_crate::TextSurfaceAnnotationPaint; fn f() { let _ = TextSurfaceAnnotationPaint::new(1, 2); }",
        "TextSurfaceAnnotationPaint",
    )?;
    assert_rejected(
        "use other_crate::TextSurfaceAnnotationPaint as Data; fn f() { let _ = Data::new(1, 2); }",
        "TextSurfaceAnnotationPaint",
    )
}

#[test]
fn dto_proof_rejects_alias_collisions_shadow_parameters_globs_and_reexports() -> io::Result<()> {
    assert_rejected(
        &format!("use {CANONICAL} as Data; use fake::Data; fn f() {{ let _ = Data::new(1, 2); }}"),
        "Data",
    )?;
    assert_rejected(
        &format!("use {CANONICAL} as Data; fn f(Data: ()) {{ let _ = Data::new(1, 2); }}"),
        "Data",
    )?;
    assert_rejected(
        &format!("use {CANONICAL} as Data; fn f() {{ let Data = (); let _ = Data::new(1, 2); }}"),
        "Data",
    )?;
    assert_rejected(
        &format!("use mystery::*; use {CANONICAL} as Data; fn f() {{ let _ = Data::new(1, 2); }}"),
        "Data",
    )?;
    assert_rejected(
        &format!("pub use {CANONICAL} as Data; fn f() {{ let _ = Data::new(1, 2); }}"),
        "Data",
    )?;
    assert_rejected(
        &format!("fn f(katana_ui_core: ()) {{ let _: {CANONICAL} = todo!(); }}"),
        "TextSurfaceAnnotationPaint",
    )?;
    assert_rejected(
        &format!("mod katana_ui_core {{}} fn f() {{ let _: {CANONICAL} = todo!(); }}"),
        "TextSurfaceAnnotationPaint",
    )
}

#[test]
fn dto_exception_does_not_allow_other_kuc_rendering_or_forbidden_host_code() -> io::Result<()> {
    assert_rejected(
        &format!(
            "use {CANONICAL} as Data; use katana_ui_core::egui::text_command_surface::EguiTextCommandSurfacePainter; fn f() {{ let _ = Data::new(1, 2); }}"
        ),
        "EguiTextCommandSurfacePainter",
    )?;
    assert_rejected(
        &format!(
            "use {CANONICAL} as Data; use katana_ui_core::egui::Button; fn f() {{ let _ = Data::new(1, 2); }}"
        ),
        "Button",
    )?;
    assert_rejected(
        &format!(
            "use {CANONICAL} as Data; use tiny_skia::Path; fn f() {{ let _ = Data::new(1, 2); }}"
        ),
        "tiny_skia",
    )?;
    assert_rejected(
        &format!(
            "use {CANONICAL} as Data; fn f(ui: &mut Ui) {{ let _ = Data::new(1, 2); ui.button(\"x\"); }}"
        ),
        "button",
    )
}
