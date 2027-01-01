use std::collections::BTreeMap;

fn resolve(
    sources: &BTreeMap<String, String>,
    root: &str,
    path: &str,
) -> syn::Result<Option<String>> {
    let mut files = BTreeMap::new();
    for (name, text) in sources {
        files.insert(name.clone(), syn::parse_file(text)?);
    }
    Ok(super::resolve(&files, root, path))
}

fn graph() -> BTreeMap<String, String> {
    [
        (
            "src/lib.rs",
            "pub mod state; pub mod action; pub use icon::*; #[cfg(foo)] mod unrelated;",
        ),
        ("src/state.rs", "pub use crate::action::Action;"),
        (
            "src/action.rs",
            "mod types { include!(\"types.rs\"); } pub use types::Action;",
        ),
        ("src/types.rs", "pub enum Action { Start, Stop(u8) }"),
    ]
    .into_iter()
    .map(|(a, b)| (a.to_owned(), b.to_owned()))
    .collect()
}

#[test]
fn resolves_definition_file_through_reexports_and_include() -> syn::Result<()> {
    assert_eq!(
        resolve(&graph(), "src/lib.rs", "crate::state::Action::Stop")?,
        Some("src/types.rs".into())
    );
    assert_eq!(
        resolve(&graph(), "src/lib.rs", "state::Action::Start")?,
        Some("src/types.rs".into())
    );
    assert_eq!(
        resolve(&graph(), "src/lib.rs", "state::Action::Missing")?,
        None
    );
    Ok(())
}

#[test]
fn rejects_missing_ambiguous_and_conditional_definitions() -> syn::Result<()> {
    let mut sources = graph();
    sources.remove("src/types.rs");
    assert_action_unresolved(&sources)?;
    sources = graph();
    sources.insert("src/action/mod.rs".into(), "".into());
    assert_action_unresolved(&sources)?;
    sources = graph();
    sources.insert(
        "src/types.rs".into(),
        "#[cfg(foo)] pub enum Action { Start }".into(),
    );
    assert_action_unresolved(&sources)?;
    sources.insert(
        "src/types.rs".into(),
        "pub enum Action { #[cfg(foo)] Start }".into(),
    );
    assert_action_unresolved(&sources)?;
    sources.insert(
        "src/types.rs".into(),
        "pub enum Action { Start } pub enum Action { Start }".into(),
    );
    assert_action_unresolved(&sources)?;
    Ok(())
}

fn assert_action_unresolved(sources: &BTreeMap<String, String>) -> syn::Result<()> {
    assert_eq!(
        resolve(sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    Ok(())
}

#[test]
fn rejects_cycles_and_nonliteral_or_escaping_includes() -> syn::Result<()> {
    let mut sources = graph();
    sources.insert(
        "src/state.rs".into(),
        "pub use crate::state::Action;".into(),
    );
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    sources.insert("src/state.rs".into(), "include!(\"state.rs\");".into());
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    sources.insert(
        "src/state.rs".into(),
        "include!(concat!(\"types\", \".rs\"));".into(),
    );
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    sources.insert("src/state.rs".into(), "include!(\"../types.rs\");".into());
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    Ok(())
}

#[test]
fn rejects_macro_attributes_and_shadowed_include() -> syn::Result<()> {
    let mut sources = graph();
    sources.insert(
        "src/types.rs".into(),
        "#[rewrite] pub enum Action { Start }".into(),
    );
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    sources = graph();
    sources.insert(
        "src/action.rs".into(),
        "mod types { use macros::shadow as include; include!(\"types.rs\"); } pub use types::Action;".into(),
    );
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    Ok(())
}

#[test]
fn rejects_growing_alias_and_backslash_include() -> syn::Result<()> {
    let mut sources = graph();
    sources.insert(
        "src/state.rs".into(),
        "pub use crate::state::Action::Nested as Action;".into(),
    );
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    sources.insert(
        "src/state.rs".into(),
        r#"include!("sub\\types.rs");"#.into(),
    );
    assert_eq!(
        resolve(&sources, "src/lib.rs", "state::Action::Start")?,
        None
    );
    Ok(())
}
