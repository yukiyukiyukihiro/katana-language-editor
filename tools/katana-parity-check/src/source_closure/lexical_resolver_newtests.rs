use std::path::Path;

use super::{LexicalPathResolver, LexicalResolution};

fn resolution(
    source: &str,
    scope: Option<&str>,
    type_name: Option<&str>,
    member: &str,
    inherent: bool,
) -> Option<LexicalResolution> {
    let file = syn::parse_file(source).ok()?;
    let mut resolver = LexicalPathResolver::from_file(&file);
    let mut pushed_scopes = 0;
    if let Some(name) = scope {
        let mut items = file.items.as_slice();
        for component in name.split("::") {
            let module = items.iter().find_map(|item| match item {
                syn::Item::Mod(module) if module.ident == component => module.content.as_ref(),
                _ => None,
            })?;
            items = &module.1;
            resolver.push_inline_module(items);
            pushed_scopes += 1;
        }
    }
    let segments = vec!["Self".to_string(), member.to_string()];
    let resolved = resolver.resolve_with_impl(
        Path::new("/fixture"),
        Path::new("/fixture/src/lib.rs"),
        &segments,
        type_name,
        inherent,
        None,
    );
    for _ in 0..pushed_scopes {
        resolver.pop_inline_module();
    }
    Some(resolved)
}

#[test]
fn inline_module_indexes_cross_impl_methods_consts_and_enum_variants() {
    let source = "mod feature { enum Mode { Ready } impl Mode { fn run() { Self::apply(); let _ = Self::LIMIT; let _ = Self::Ready; } } impl Mode { const LIMIT: u8 = 1; fn apply() {} } }";
    for member in ["apply", "LIMIT", "Ready"] {
        assert!(
            matches!(
                resolution(source, Some("feature"), Some("Mode"), member, true),
                Some(LexicalResolution::Local(_))
            ),
            "{member} should resolve within its inline module"
        );
    }
}

#[test]
fn nested_and_sibling_same_name_types_remain_scope_isolated() {
    let source = "mod left { mod nested { enum Mode { Inner } impl Mode { fn apply() {} } } enum Mode { Left } impl Mode { fn left() {} } } mod right { enum Mode { Right } impl Mode { fn right() {} } }";
    assert!(matches!(
        resolution(source, Some("left"), Some("Mode"), "left", true),
        Some(LexicalResolution::Local(_))
    ));
    assert!(matches!(
        resolution(source, Some("right"), Some("Mode"), "left", true),
        Some(LexicalResolution::Unresolved { .. })
    ));
    assert!(matches!(
        resolution(source, Some("left"), Some("Mode"), "Inner", true),
        Some(LexicalResolution::Unresolved { .. })
    ));
    assert!(matches!(
        resolution(source, Some("left::nested"), Some("Mode"), "Inner", true),
        Some(LexicalResolution::Local(_))
    ));
}

#[test]
fn trait_impl_keeps_existing_unique_inherent_member_resolution() {
    let source = "mod feature { struct Editor; impl Editor { fn apply() {} } }";
    assert!(matches!(
        resolution(source, Some("feature"), Some("Editor"), "apply", false),
        Some(LexicalResolution::Local(_))
    ));
}

#[test]
fn trait_generic_macro_ambiguous_and_unknown_targets_stay_unresolved() {
    let source = "mod feature { enum Mode { Ready } impl Mode { fn apply() {} } impl<T> Generic<T> { fn apply() {} } struct Applied<T>(T); impl Applied<u8> { fn run() {} } macro_rules! generated { () => { fn hidden() {} } } generated!(); enum Clash { One } enum Clash { Two } struct Collision; enum Collision { Variant } }";
    for (type_name, member, inherent) in [
        (None, "apply", false),
        (Some("Generic"), "apply", true),
        (Some("Applied<u8>"), "run", true),
        (Some("Mode"), "hidden", true),
        (Some("Clash"), "One", true),
        (Some("Collision"), "Variant", true),
        (Some("Missing"), "unknown", true),
    ] {
        assert!(
            matches!(
                resolution(source, Some("feature"), type_name, member, inherent),
                Some(LexicalResolution::Unresolved { .. })
            ),
            "{type_name:?}::{member} must remain unresolved"
        );
    }
}
