use proc_macro2::{TokenStream, TokenTree};
use syn::visit::Visit;

pub(super) fn contains_string_literal(expression: &syn::Expr) -> bool {
    let mut visitor = StringLiteralVisitor::default();
    visitor.visit_expr(expression);
    visitor.found
}

#[derive(Default)]
struct StringLiteralVisitor {
    found: bool,
}

impl<'ast> Visit<'ast> for StringLiteralVisitor {
    fn visit_lit_str(&mut self, _literal: &'ast syn::LitStr) {
        self.found = true;
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        let Some(segment) = mac.path.segments.last() else {
            return;
        };
        if !matches!(
            segment.ident.to_string().as_str(),
            "format" | "format_args" | "concat"
        ) {
            return;
        }
        self.found |= contains_literal_token(mac.tokens.clone());
    }
}

/* WHY: マクロ入力は式リストとは限らない。入れ子のトークンから表示文字列を調べる。 */
fn contains_literal_token(tokens: TokenStream) -> bool {
    tokens.into_iter().any(|token| match token {
        TokenTree::Literal(literal) => matches!(syn::Lit::new(literal), syn::Lit::Str(_)),
        TokenTree::Group(group) => contains_literal_token(group.stream()),
        _ => false,
    })
}
