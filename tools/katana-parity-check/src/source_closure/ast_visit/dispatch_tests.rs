use super::direct_handler_calls;

type Inspection = (
    Vec<String>,
    Vec<super::super::scan_state::HandlerCallFact>,
    Vec<String>,
);

fn inspect(source: &str) -> syn::Result<Inspection> {
    let expression: syn::Expr = syn::parse_str(source)?;
    Ok(direct_handler_calls(
        &expression,
        "src/dispatch.rs",
        std::path::Path::new("/repo"),
        std::path::Path::new("/repo/src/dispatch.rs"),
        None,
    ))
}

#[test]
fn single_member_vec_argument_keeps_outer_call_unresolved_with_exact_evidence() -> syn::Result<()> {
    for (action, macro_name, argument, columns) in [
        ("CreateTabGroup", "vec", "vec![member]", "40-1:52"),
        ("CreateTabGroup", "std::vec", "std::vec![member]", "40-1:57"),
        ("AddTabToGroup", "vec", "vec![member]", "39-1:51"),
        ("AddTabToGroup", "std::vec", "std::vec![member]", "39-1:56"),
    ] {
        let source = format!("self.handler(AppAction::{action}, {argument})");
        let (calls, facts, reasons) = inspect(&source)?;

        assert_eq!(calls, ["self.handler"]);
        assert_eq!(facts.len(), 1);
        assert_eq!(facts[0].syntax, "self.handler");
        assert!(reasons.iter().any(|reason| {
                reason == &format!(
                    "outer handler call `self.handler` has unresolved `{macro_name}!` argument: macro expansion and path resolution are not proven; argument_index=1 (zero-based); argument_span=katana:src/dispatch.rs:1:{columns}"
                )
            }));
    }
    Ok(())
}

#[test]
fn multiline_macro_arguments_keep_exact_spans_and_zero_based_indices() -> syn::Result<()> {
    let source = "self.handler(\n    AppAction::CreateTabGroup,\n    vec![member],\n    std::vec![other],\n)";
    let (_, _, reasons) = inspect(source)?;

    assert!(reasons.iter().any(|reason| {
        reason == "outer handler call `self.handler` has unresolved `vec!` argument: macro expansion and path resolution are not proven; argument_index=1 (zero-based); argument_span=katana:src/dispatch.rs:3:4-3:16"
    }));
    assert!(reasons.iter().any(|reason| {
        reason == "outer handler call `self.handler` has unresolved `std::vec!` argument: macro expansion and path resolution are not proven; argument_index=2 (zero-based); argument_span=katana:src/dispatch.rs:4:4-4:20"
    }));
    Ok(())
}

#[test]
fn sibling_or_nested_macro_does_not_receive_direct_argument_diagnostic() -> syn::Result<()> {
    for source in [
        "{ self.handler(AppAction::CreateTabGroup, members); vec![other] }",
        "(|| self.handler(AppAction::CreateTabGroup, vec![member]))()",
    ] {
        let (_, _, reasons) = inspect(source)?;
        assert!(reasons.iter().any(|reason| {
            reason == "macro, closure, trait, or indirect dispatch remains unresolved"
        }));
        assert!(!reasons.iter().any(|reason| {
            reason.starts_with("outer handler call `self.handler` has unresolved")
        }));
    }
    Ok(())
}
