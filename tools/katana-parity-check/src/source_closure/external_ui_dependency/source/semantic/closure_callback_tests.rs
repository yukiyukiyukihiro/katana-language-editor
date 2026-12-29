use super::collect;

#[test]
fn records_only_an_invoked_unique_local_callback() -> Result<(), syn::Error> {
    let source = "struct TextEdit; fn events() {} impl TextEdit { fn show() { let callback = || events(); callback(); } }";
    let file = syn::parse_file(source)?;
    let edges = collect(&[("src/widgets/text_edit/builder.rs".into(), file)]);
    assert_eq!(edges.len(), 1);
    assert_eq!(edges[0].target_symbol, "events");
    Ok(())
}

#[test]
fn rejects_shadowed_and_macro_invocation_routes() -> Result<(), syn::Error> {
    for body in [
        "let callback = || events(); callback(); let callback = || (); callback();",
        "let callback = || events(); invoke!(callback());",
    ] {
        let source =
            format!("struct TextEdit; fn events() {{}} impl TextEdit {{ fn show() {{ {body} }} }}");
        let file = syn::parse_file(&source)?;
        assert!(collect(&[("src/widgets/text_edit/builder.rs".into(), file)]).is_empty());
    }
    Ok(())
}
