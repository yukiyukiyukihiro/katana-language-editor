use super::tests::lint;

#[test]
fn opaque_kuc_selection_state_cannot_enter_neutral_semantics() -> syn::Result<()> {
    let rejected = [
        "use katana_ui_core::egui::text_command_surface::KucUiSelectionSnapshot;",
        "struct EditingHistory { saved: Option<KucUiSelectionSnapshot> }",
        "type SavedCaret = wrapper::KucUiSelectionRestoreRequest;",
        "fn restore_ui_selection_once() {}",
    ];
    for root in ["editing", "markdown", "search"] {
        for source in rejected {
            for path in [
                format!("crates/katana-language-editor/src/{root}.rs"),
                format!("crates/katana-language-editor/src/{root}/module.rs"),
            ] {
                assert!(
                    !lint(&path, source)?.is_empty(),
                    "accepted in {path}: {source}"
                );
            }
        }
    }
    Ok(())
}
