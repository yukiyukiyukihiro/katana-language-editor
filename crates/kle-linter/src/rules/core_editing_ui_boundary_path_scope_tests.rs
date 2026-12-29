use super::is_neutral_semantic;
use std::path::Path;

#[test]
fn ui_boundary_scope_does_not_cover_adapters_or_storybook_launcher() {
    for root in ["editing", "markdown", "search"] {
        assert!(is_neutral_semantic(Path::new(&format!(
            "crates/katana-language-editor/src/{root}.rs"
        ))));
        assert!(is_neutral_semantic(Path::new(&format!(
            "crates/katana-language-editor/src/{root}/module.rs"
        ))));
    }
    for path in [
        "crates/katana-language-editor-egui/src/editing.rs",
        "tools/kle-storybook/src/editing.rs",
        "crates/katana-language-editor/src/adapter/editing.rs",
        "crates/katana-language-editor/src/launcher/editing.rs",
    ] {
        assert!(
            !is_neutral_semantic(Path::new(path)),
            "unexpected exemption: {path}"
        );
    }
}
