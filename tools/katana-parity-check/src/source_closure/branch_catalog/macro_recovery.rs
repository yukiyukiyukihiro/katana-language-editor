use syn::{Expr, Macro};

use super::super::ast_scan::VecMacroInput;

/* WHY: cfg の所有範囲と分岐の走査で、復元する式と順序を一致させる。 */
pub(super) fn visit(
    node: &Macro,
    ambiguous: bool,
    mut visit_expr: impl FnMut(&Expr),
) -> Result<(), String> {
    let Some(input) = VecMacroInput::parse_supported(node, ambiguous)? else {
        return Ok(());
    };
    match input {
        VecMacroInput::List(items) => {
            for item in &items {
                visit_expr(item);
            }
        }
        VecMacroInput::Repeat { value, count } => {
            visit_expr(&value);
            visit_expr(&count);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::visit;
    use syn::{Expr, parse_quote};

    #[test]
    fn ignores_unrelated_tokens_but_rejects_malformed_supported_vec() {
        let bare = parse_quote!(vec![x;]);
        let foreign = parse_quote!(other::vec![x;]);
        let absolute = parse_quote!(::std::vec![x;]);
        let mut seen = 0;
        let mut count = |_: &Expr| seen += 1;
        assert!(visit(&bare, true, &mut count).is_ok());
        assert!(visit(&foreign, false, &mut count).is_ok());
        assert!(visit(&bare, false, &mut count).is_err());
        assert!(visit(&absolute, true, &mut count).is_err());
        assert_eq!(seen, 0);
    }

    #[test]
    fn visits_list_and_repeat_expressions_once_in_source_order() -> Result<(), String> {
        let list = parse_quote!(vec![a, b,]);
        let repeat = parse_quote!(::alloc::vec![c; n]);
        let mut seen = Vec::new();
        let mut record = |expr: &Expr| {
            if let Expr::Path(path) = expr {
                seen.push(path.path.segments[0].ident.to_string());
            }
        };
        visit(&list, false, &mut record)?;
        visit(&repeat, true, &mut record)?;
        assert_eq!(seen, ["a", "b", "c", "n"]);
        Ok(())
    }
}
