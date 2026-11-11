use super::*;

#[test]
fn ignores_cfg_text_in_comments_literals_docs_and_macro_tokens() -> Result<(), String> {
    let source = concat!(
        "\n// #[cfg(unknown predicate)]\n/* #[cfg(unknown predicate)] */\n/// #[cfg(unknown predicate)]\n",
        r####"#[doc = "#[cfg(unknown predicate)]"]
fn literals() {
    let _ = "#[cfg(unknown predicate)]";
    let _ = r###"#[cfg(unknown predicate)]"###;
    let _ = b"#[cfg(unknown predicate)]";
    let _ = br###"#[cfg(unknown predicate)]"###;
}
ignored! { #[cfg(unknown predicate)] fn unexpanded() {} }
#[cfg(unix)] fn actual() {}
"####,
    );
    let records = scan_cfg_edges("src/lib.rs", source.as_bytes(), &BTreeSet::new())?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].predicate, "unix");
    assert_eq!(records[0].span, "src/lib.rs:13:13");
    Ok(())
}

#[test]
fn captures_spaced_attributes_with_original_full_bracket_span() -> Result<(), String> {
    let source = "# [ cfg (\n target_os = \"macos\"\n )\n ]\nfn gated() {}";
    let values = ["target_os=\"macos\"".to_string()].into();
    let records = scan_cfg_edges("src/lib.rs", source.as_bytes(), &values)?;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].predicate, "target_os=\"macos\"");
    assert_eq!(records[0].span, "src/lib.rs:1:4");
    assert!(records[0].active);
    Ok(())
}

#[test]
fn normalizes_cfg_tokens_without_changing_source_span_and_preserves_cfg_attr() -> Result<(), String>
{
    let source = "#[cfg(\n    all( target_os = \"macos\", unix )\n)]\nfn one() {}\n#[cfg_attr(\n    target_os = \"windows\", derive(Clone)\n)]\nfn two() {}";
    let records = scan_cfg_edges("src/lib.rs", source.as_bytes(), &BTreeSet::new())?;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].predicate, "all(target_os=\"macos\",unix)");
    assert_eq!(records[0].span, "src/lib.rs:1:3");
    assert_eq!(records[1].predicate, "target_os=\"windows\"");
    assert_eq!(records[1].span, "src/lib.rs:5:7");
    Ok(())
}

#[test]
fn captures_only_cfg_attr_condition_without_interpreting_generated_attributes() -> Result<(), String>
{
    let source = "# [cfg_attr(\n all(not(windows), any(unix, target_os = \"macos\")),\n cfg(target_os = \"windows\"),\n doc = \"a,b #[cfg(unknown predicate)]\",\n)]\nfn attributed() {}";
    let values = ["unix".to_string()].into();
    let records = scan_cfg_edges("src/lib.rs", source.as_bytes(), &values)?;
    assert_eq!(records.len(), 1);
    assert_eq!(
        records[0].predicate,
        "all(not(windows),any(unix,target_os=\"macos\"))"
    );
    assert_eq!(records[0].span, "src/lib.rs:1:5");
    assert!(records[0].active);
    Ok(())
}

#[test]
fn rejects_unsupported_cfg_syntax_instead_of_skipping_it() -> Result<(), String> {
    for source in [
        "#[cfg(unknown predicate)] fn item() {}",
        "#[cfg(custom : : flag)] fn item() {}",
        "#[cfg(mystery(unix))] fn item() {}",
        "#[cfg(all(unix, mystery(windows)))] fn item() {}",
        "#[cfg(not(unix, windows))] fn item() {}",
        "#[cfg(not())] fn item() {}",
        "#[cfg(all[unix])] fn item() {}",
        "#[cfg[unix]] fn item() {}",
        "#[cfg(target_os = \"linux\" + \"other\")] fn item() {}",
        "#[cfg_attr(mystery(unix), inline)] fn item() {}",
        "#[cfg_attr(unix)] fn item() {}",
    ] {
        let error = match scan_cfg_edges("src/lib.rs", source.as_bytes(), &BTreeSet::new()) {
            Err(error) => error,
            Ok(_) => return Err(format!("unsupported predicate was accepted: {source}")),
        };
        assert!(error.contains("unresolved cfg predicate"), "{error}");
    }
    Ok(())
}

#[test]
fn captures_rust_empty_any_and_all_truth_values() -> Result<(), String> {
    let source = "#[cfg(any())] fn never() {}\n#[cfg(all())] fn always() {}\n#[cfg_attr(any(), inline)] fn unchanged() {}\n#[cfg_attr(all(), inline)] fn inlined() {}";
    let records = scan_cfg_edges("src/lib.rs", source.as_bytes(), &BTreeSet::new())?;
    assert_eq!(records.len(), 4);
    assert_eq!(
        records
            .iter()
            .map(|record| (record.predicate.as_str(), record.active))
            .collect::<Vec<_>>(),
        [
            ("any()", false),
            ("all()", true),
            ("any()", false),
            ("all()", true)
        ]
    );
    Ok(())
}

#[test]
fn evaluates_nested_operators_and_trailing_commas() -> Result<(), String> {
    let values = ["unix".to_string(), "target_os=\"macos\"".to_string()].into();
    assert!(crate::source_closure::operational_cfg_predicate::eval_cfg(
        "all(unix, any(windows, target_os=\"macos\",),)",
        &values
    )?);
    assert!(crate::source_closure::operational_cfg_predicate::eval_cfg(
        "not(any(windows, all(target_os=\"linux\",),),)",
        &values
    )?);
    assert!(crate::source_closure::operational_cfg_predicate::eval_cfg(
        "any(unix,)",
        &values
    )?);
    assert!(crate::source_closure::operational_cfg_predicate::eval_cfg(
        "all(unix,)",
        &values
    )?);
    Ok(())
}

#[test]
fn rejects_empty_terms_unknown_operators_and_non_short_circuited_errors() {
    let values = ["unix".to_string()].into();
    for predicate in [
        "any(,unix)",
        "all(unix,,windows)",
        "mystery(unix)",
        "any(unix, mystery(windows))",
        "all(windows, mystery(unix))",
        r####"kle_probe = "line\nbreak""####,
        r####"kle_probe = "line\rbreak""####,
    ] {
        assert!(
            crate::source_closure::operational_cfg_predicate::eval_cfg(predicate, &values).is_err(),
            "accepted {predicate}"
        );
    }
}

#[test]
fn matches_escaped_and_raw_string_values_as_rustc_cfg_output() -> Result<(), String> {
    let values = [r####"kle_probe="a"b,c""####.to_string()].into();
    assert!(crate::source_closure::operational_cfg_predicate::eval_cfg(
        r####"kle_probe = "a\"b,c""####,
        &values
    )?);
    assert!(crate::source_closure::operational_cfg_predicate::eval_cfg(
        r###"kle_probe = r#"a"b,c"#"###,
        &values
    )?);
    Ok(())
}

#[test]
fn visits_inner_and_nested_real_attributes_without_expanding_macros() -> Result<(), String> {
    let source = "#![cfg(unix)]\nmod nested { #[cfg(target_os = \"macos\")] fn f() {} }\nmacro_rules! skipped { () => { #[cfg(mystery(unix))] fn f() {} } }";
    let records = scan_cfg_edges("src/lib.rs", source.as_bytes(), &BTreeSet::new())?;
    assert_eq!(records.len(), 2);
    assert_eq!(records[0].predicate, "unix");
    assert_eq!(records[1].predicate, "target_os=\"macos\"");
    Ok(())
}
