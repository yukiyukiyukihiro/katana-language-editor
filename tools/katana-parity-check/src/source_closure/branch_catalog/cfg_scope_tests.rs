use super::*;

fn point(source: &str, needle: &str) -> Result<ParsedSpan, String> {
    let offset = source.find(needle).ok_or("fixture needle missing")?;
    let prefix = &source[..offset];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let column = prefix
        .rsplit('\n')
        .next()
        .ok_or("fixture prefix missing")?
        .chars()
        .count();
    Ok(ParsedSpan {
        start_line: line,
        start_column: column,
        end_line: line,
        end_column: column + needle.chars().count(),
    })
}

#[test]
fn keeps_nested_guards_without_leaking_to_same_line_sibling() -> Result<(), String> {
    let source = "#[cfg(unix)] mod a { #[cfg(target_os = \"macos\")] fn f() { if true {} } fn g() { if false {} } } fn h() { if 1 == 1 {} }";
    let index = CfgScopeIndex::parse(source)?;
    let predicates = |needle| -> Result<Vec<&str>, String> {
        Ok(index
            .enclosing(&point(source, needle)?)
            .iter()
            .map(|guard| guard.predicate.as_str())
            .collect())
    };
    assert_eq!(predicates("if true")?, ["unix", "target_os=\"macos\""]);
    assert_eq!(predicates("if false")?, ["unix"]);
    assert!(predicates("if 1")?.is_empty());
    Ok(())
}

#[test]
fn cfg_attr_comments_and_literals_are_not_exclusion_guards() -> Result<(), String> {
    let source = "// #[cfg(windows)]\n#[cfg_attr(windows, inline)] fn f() { let _ = \"#[cfg(windows)]\"; if true {} }";
    let index = CfgScopeIndex::parse(source)?;
    assert!(index.guards.is_empty());
    assert!(index.enclosing(&point(source, "if true")?).is_empty());
    Ok(())
}

#[test]
fn statement_guard_does_not_disable_its_parent_or_next_statement() -> Result<(), String> {
    let source = "fn f() { #[cfg(unix)] let _ = if true { 1 } else { 0 }; if false {} }";
    let index = CfgScopeIndex::parse(source)?;
    let guards = index.enclosing(&point(source, "if true")?);
    assert_eq!(guards.len(), 1);
    assert_eq!(guards[0].predicate, "unix");
    assert_eq!(guards[0].attribute_span.start().line, 1);
    assert!(index.enclosing(&point(source, "if false")?).is_empty());
    Ok(())
}

#[test]
fn refuses_unproven_conditional_cfg_instead_of_claiming_active_profiles() {
    for source in [
        "#[cfg_attr(unix, cfg(target_os = \"macos\"))] fn f() { if true {} }",
        "#[cfg_attr(unix, cfg_attr(debug_assertions, cfg(windows)))] fn f() {}",
    ] {
        assert!(CfgScopeIndex::parse(source).is_err());
    }
}
