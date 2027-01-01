use super::*;
use std::path::Path;
use syn::visit::Visit;

pub(super) fn lint(path: &str, source: &str) -> syn::Result<Vec<Violation>> {
    let file = crate::rules::parse_fixture(source)?;
    let mut visitor = Visitor {
        file: path.into(),
        violations: Vec::new(),
        std_aliases: super::io_boundary::StdAliasScopes::default(),
        semantic: is_neutral_semantic(Path::new(path)),
    };
    visitor.visit_file(&file);
    Ok(visitor.violations)
}

#[test]
fn rejects_ui_runtime_and_rendering_names_in_core_editing() -> syn::Result<()> {
    let rejected = [
        "use egui::Rect;",
        "struct UiTextEdit;",
        "fn render_glyph() {}",
        "struct ImeGeometry { ime_rect: usize }",
        "fn hit_test_caret() {}",
        "use egui as semantic_types;",
        "use r#egui as semantic_types;",
        "use ::wrapper::r#egui::Rect as UiRect;",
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

#[test]
fn rejects_renderer_dependency_crates_in_every_semantic_root_module() -> syn::Result<()> {
    let rejected = [
        "use fontdb::Database;",
        "use ::wrapper::r#tiny_skia::Path;",
        "use resvg::Tree;",
        "use swash::Font;",
        "use fontdue::Font;",
        "use rustybuzz::Face;",
        "fn raw_path() { let _ = ::wrapper::egui::Rect; }",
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

#[test]
fn permits_semantic_editing_types_and_operations_in_core_scope() -> syn::Result<()> {
    let source = "struct ByteSelection { start: usize, end: usize } struct DocumentSnapshot { text: String } struct EditTransaction; struct EditingHistory; fn replace_all(snapshot: &DocumentSnapshot) -> EditTransaction { let direction = snapshot.text.len(); let previous_index = direction; let timestamp = previous_index; EditTransaction }";
    for root in ["editing", "markdown", "search"] {
        for path in [
            format!("crates/katana-language-editor/src/{root}.rs"),
            format!("crates/katana-language-editor/src/{root}/module.rs"),
        ] {
            assert!(lint(&path, source)?.is_empty(), "rejected in {path}");
        }
    }
    Ok(())
}

#[test]
fn permits_names_that_only_contain_forbidden_substrings() -> syn::Result<()> {
    let source = "fn semantic_names(direction: usize, previous_index: usize, timestamp: u64) { let _ = (direction, previous_index, timestamp); }";
    for path in [
        "crates/katana-language-editor/src/editing.rs",
        "crates/katana-language-editor/src/markdown.rs",
        "crates/katana-language-editor/src/search.rs",
    ] {
        assert!(lint(path, source)?.is_empty(), "rejected in {path}");
    }
    Ok(())
}

#[test]
fn rejects_dependency_aliases_and_ui_types_in_every_semantic_root_module() -> syn::Result<()> {
    let source = "use egui as semantic_types; struct ImeGeometry;";
    for root in ["editing", "markdown", "search"] {
        for path in [
            format!("crates/katana-language-editor/src/{root}.rs"),
            format!("crates/katana-language-editor/src/{root}/module.rs"),
        ] {
            assert!(!lint(&path, source)?.is_empty(), "accepted in {path}");
        }
    }
    Ok(())
}

#[test]
fn rejects_os_and_clipboard_backends_but_allows_memory_only_io() -> syn::Result<()> {
    let rejected = [
        "use arboard::Clipboard;",
        "use r#rfd::FileDialog as Picker;",
        "use clipboard_rs::ClipboardContext;",
        "use native_dialog::FileDialog;",
        "use ::wrapper::r#arboard::Clipboard;",
        "fn access() { let _ = ::wrapper::r#native_dialog::FileDialog; }",
        "fn access() { let _ = ::std::fs::read(\"x\"); }",
        "fn access() { let _ = std::process::Command::new(\"x\"); }",
        "fn access() { let _ = std::net::TcpStream::connect(\"x\"); }",
        "use std::fs as filesystem;",
    ];
    for root in ["editing", "markdown", "search"] {
        for source in rejected {
            let path = format!("crates/katana-language-editor/src/{root}/module.rs");
            assert!(!lint(&path, source)?.is_empty(), "accepted: {source}");
        }
    }
    Ok(())
}

#[test]
fn permits_memory_io_formatting_and_semantic_path_types() -> syn::Result<()> {
    let source = "use std::io::Cursor; use std::fmt; use std::sync::Arc; use std::path::Path; use std as platform; fn edit() { let _ = Cursor::new(Vec::<u8>::new()); let _ = platform::io::Cursor::new(Vec::<u8>::new()); }";
    for root in ["editing", "markdown", "search"] {
        let path = format!("crates/katana-language-editor/src/{root}/module.rs");
        assert!(lint(&path, source)?.is_empty(), "rejected: {path}");
    }
    Ok(())
}

#[test]
fn rejects_filesystem_paths_through_scoped_std_aliases() -> syn::Result<()> {
    let rejected = [
        "use std as platform; fn bad() { let _ = platform::fs::read(\"x\"); }",
        "use std::{self as platform}; fn bad() { let _ = platform::fs::read(\"x\"); }",
        "use r#std as platform; fn bad() { let _ = platform::net::TcpStream::connect(\"x\"); }",
    ];
    for source in rejected {
        assert!(
            !lint(
                "crates/katana-language-editor/src/editing/module.rs",
                source
            )?
            .is_empty(),
            "accepted: {source}"
        );
    }
    Ok(())
}

#[test]
fn std_aliases_do_not_leak_across_inline_modules_and_keep_memory_io_allowed() -> syn::Result<()> {
    let source = r#"
mod filesystem {
    use std as platform;
    fn bad() { let _ = platform::fs::read("x"); }
}
mod memory {
    use std::io as platform;
    fn pure() { let _ = platform::Cursor::new(Vec::<u8>::new()); }
}
"#;
    let violations = lint(
        "crates/katana-language-editor/src/editing/module.rs",
        source,
    )?;
    assert_eq!(violations.len(), 1);
    Ok(())
}

#[path = "core_editing_ui_boundary_path_scope_tests.rs"]
mod path_scope_tests;
