use super::{collect, sources};

#[test]
fn rejects_a_shadowed_exact_constructor_binding() -> Result<(), syn::Error> {
    let edges = collect(&sources(
        "struct TextEdit; struct TextEditState; struct Other; impl TextEditState { fn new() -> Self { Self } fn store(&self) {} } impl TextEdit { fn show() {} fn load_state() {} fn store_state() { let state = TextEditState::new(); let state = Other; state.store(); } }",
    )?);
    assert!(
        !edges
            .iter()
            .any(|edge| edge.target_symbol == "TextEditState::store")
    );
    Ok(())
}

#[test]
fn records_derived_option_default_and_clone_chain() -> Result<(), syn::Error> {
    let edges = collect(&sources(
        "struct TextEdit; #[derive(Clone, Default)] struct TextEditState; impl TextEditState { fn load() -> Option<Self> { None } fn store(self) {} } impl TextEdit { fn show() { let state = TextEditState::load().unwrap_or_default(); state.clone().store(); } fn load_state() {} fn store_state() {} }",
    )?);
    assert!(edges.iter().any(|edge| edge.from_symbol == "TextEdit::show"
        && edge.kind == "method_call"
        && edge.target_symbol == "TextEditState::store"));
    Ok(())
}

#[test]
fn rejects_option_default_and_clone_without_source_derives() -> Result<(), syn::Error> {
    let edges = collect(&sources(
        "struct TextEdit; struct TextEditState; impl TextEditState { fn load() -> Option<Self> { None } fn store(self) {} } impl TextEdit { fn show() { let state = TextEditState::load().unwrap_or_default(); state.clone().store(); } fn load_state() {} fn store_state() {} }",
    )?);
    assert!(
        !edges
            .iter()
            .any(|edge| edge.target_symbol == "TextEditState::store")
    );
    Ok(())
}

#[test]
fn rejects_calls_inside_closures() -> Result<(), syn::Error> {
    let edges = collect(&sources(
        "struct TextEdit; struct TextEditState; impl TextEditState { fn load() {} } impl TextEdit { fn show() { let deferred = || TextEditState::load(); deferred(); } fn load_state() {} fn store_state() {} }",
    )?);
    assert!(edges.is_empty(), "{edges:?}");
    Ok(())
}
