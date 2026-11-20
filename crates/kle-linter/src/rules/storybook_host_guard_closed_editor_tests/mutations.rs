use super::rejected;
use std::io;

#[test]
fn strict_closed_editor_rejects_type_origin_and_provider_mutations() -> io::Result<()> {
    for &(old, changed) in TYPE_MUTATIONS {
        rejected(old, changed)?;
    }
    Ok(())
}

#[test]
fn strict_closed_editor_rejects_pass_loss_and_foreign_observation() -> io::Result<()> {
    for &(old, changed) in PASS_MUTATIONS {
        rejected(old, changed)?;
    }
    Ok(())
}

const TYPE_MUTATIONS: &[(&str, &str)] = &[
    (
        "&mut EguiTextCommandSurfaceEditor<LeaseProvider>",
        "&EguiTextCommandSurfaceEditor<LeaseProvider>",
    ),
    (
        "&mut EguiTextCommandSurfaceEditor<LeaseProvider>",
        "&mut EguiTextCommandSurfaceEditor<ForeignProvider>",
    ),
    (
        "&mut EguiTextCommandSurfaceEditor<LeaseProvider>",
        "&mut EguiTextCommandSurfaceEditor<LeaseProvider, Extra>",
    ),
    (
        "use katana_language_editor_egui::EguiTextCommandSurfaceEditor;",
        "use counterfeit::EguiTextCommandSurfaceEditor;",
    ),
    (
        "use katana_language_editor_egui::EguiTextCommandSurfaceEditor;",
        "type EguiTextCommandSurfaceEditor<P> = katana_language_editor_egui::EguiTextCommandSurfaceEditor<P>;",
    ),
    (
        "use crate::LeaseProvider;",
        "use counterfeit::LeaseProvider;",
    ),
    ("&mut Dispatch", "&Dispatch"),
    (
        "use crate::search_navigation::rendered_root_tests::support::transport::Dispatch;",
        "use counterfeit::Dispatch;",
    ),
    ("context: &Context", "context: &mut Context"),
    ("ClosedPasses::new()", "CounterfeitPasses::new()"),
];

const PASS_MUTATIONS: &[(&str, &str)] = &[
    (
        "editor.ui_selection_before_input()",
        "foreign.ui_selection_before_input()",
    ),
    (
        "editor.show_with_closed_frame(inner, dispatch)",
        "foreign.show_with_closed_frame(inner, dispatch)",
    ),
    (
        "editor.show_with_closed_frame(inner, dispatch)",
        "editor.show_with_closed_frame(inner, foreign_dispatch)",
    ),
    (
        "editor.show_with_closed_frame(inner, dispatch)",
        "editor.show(inner, dispatch)",
    ),
    (
        "editor.show_with_closed_frame(inner, dispatch)",
        "editor.show_with_closed_frame::<Dispatch>(inner, dispatch)",
    ),
    (
        "frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch));",
        "let _ = editor.show_with_closed_frame(inner, dispatch);",
    ),
    (
        "frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch));",
        "frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch)); frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch));",
    ),
    (
        "frame.finish(output.platform_output.num_completed_passes)",
        "frame.finish(1)",
    ),
    (
        "let frame = frame.finish(output.platform_output.num_completed_passes)?;",
        "let frame = frame;",
    ),
    (
        "let frame = frame.finish(output.platform_output.num_completed_passes)?;",
        "let frame = foreign.finish(output.platform_output.num_completed_passes)?;",
    ),
    ("input(events)", "foreign_input(events)"),
    ("Ok((frame, output))", "Ok((foreign, output))"),
    (
        "frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch));",
        "frame.record(editor.ui_selection_before_input(), editor.show_with_closed_frame(inner, dispatch)); host.undo();",
    ),
];
