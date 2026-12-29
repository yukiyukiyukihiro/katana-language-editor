use super::{VecMacroInput, file_has_bare_vec_ambiguity, parse_vec_macro};

fn macro_node(source: &str) -> Result<syn::Macro, String> {
    let expression = syn::parse_str::<syn::Expr>(source)
        .map_err(|error| format!("fixture parse failed: {error}"))?;
    match expression {
        syn::Expr::Macro(expression) => Ok(expression.mac),
        _ => Err("fixture is not a macro expression".to_string()),
    }
}

fn scan_source(
    source: &str,
    label: &str,
) -> Result<super::super::super::scan_state::ScanState, String> {
    let file = syn::parse_file(source).map_err(|error| format!("source parse failed: {error}"))?;
    let root =
        std::env::temp_dir().join(format!("kle-macro-recovery-{label}-{}", std::process::id()));
    let path = root.join("src").join("lib.rs");
    let mut state = super::super::super::scan_state::ScanState::default();
    let mut discovered = Vec::new();
    super::super::SourceClosureVisitor::new(
        &root,
        &path,
        "src/lib.rs",
        &mut state,
        &mut discovered,
    )
    .scan_file(&file);
    Ok(state)
}

#[test]
fn parses_empty_two_three_element_trailing_list_and_repeat() -> Result<(), String> {
    let empty = macro_node("vec![]")?;
    if !matches!(parse_vec_macro(&empty, false), Ok(VecMacroInput::List(items)) if items.is_empty())
    {
        return Err("empty vec list was not recovered".to_string());
    }
    let two = macro_node("vec![first(), second(),]")?;
    if !matches!(parse_vec_macro(&two, false), Ok(VecMacroInput::List(items)) if items.len() == 2) {
        return Err("two-element vec list was not recovered".to_string());
    }
    let three = macro_node("vec![first(), second(), third(),]")?;
    if !matches!(parse_vec_macro(&three, false), Ok(VecMacroInput::List(items)) if items.len() == 3)
    {
        return Err("three-element vec list was not recovered".to_string());
    }
    let repeat = macro_node("vec![value(); count()]")?;
    if !matches!(
        parse_vec_macro(&repeat, false),
        Ok(VecMacroInput::Repeat { .. })
    ) {
        return Err("repeat vec form was not recovered".to_string());
    }
    Ok(())
}

#[test]
fn rejects_repetition_unknown_macros_and_malformed_tokens_deterministically() -> Result<(), String>
{
    let repetition = macro_node("vec![$($x:expr),*]")?;
    if parse_vec_macro(&repetition, false).is_ok() {
        return Err("macro repetition was incorrectly recovered".to_string());
    }
    let custom = macro_node("custom![value]")?;
    if parse_vec_macro(&custom, false).is_ok() {
        return Err("custom macro was incorrectly recovered".to_string());
    }
    let malformed = macro_node("vec![value,,]")?;
    let first = parse_vec_macro(&malformed, false)
        .err()
        .ok_or_else(|| "malformed vec unexpectedly parsed".to_string())?;
    let second = parse_vec_macro(&malformed, false)
        .err()
        .ok_or_else(|| "malformed vec unexpectedly parsed".to_string())?;
    if first != second {
        return Err("malformed vec recovery was nondeterministic".to_string());
    }
    Ok(())
}

#[test]
fn blocks_bare_vec_when_resolution_is_ambiguous_but_allows_absolute_paths() -> Result<(), String> {
    let shadowed =
        syn::parse_str::<syn::File>("macro_rules! vec { ($x:expr) => {}; } fn f() { vec![1]; }")
            .map_err(|error| format!("shadowing fixture parse failed: {error}"))?;
    if !file_has_bare_vec_ambiguity(&shadowed) {
        return Err("local vec macro did not block bare recovery".to_string());
    }
    let bare = macro_node("vec![1]")?;
    if parse_vec_macro(&bare, true).is_ok() {
        return Err("ambiguous bare vec was recovered".to_string());
    }
    let absolute = macro_node("::std::vec![1]")?;
    if parse_vec_macro(&absolute, true).is_err() {
        return Err("absolute std vec was not recovered".to_string());
    }
    Ok(())
}

#[path = "macro_recovery_tests/visitor_tests.rs"]
mod visitor_tests;
