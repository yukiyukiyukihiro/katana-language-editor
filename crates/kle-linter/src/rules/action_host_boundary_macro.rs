use super::Visitor;
use syn::spanned::Spanned;

pub(super) fn inspect(visitor: &mut Visitor, node: &syn::Macro) {
    let name = node
        .path
        .segments
        .last()
        .map(|segment| segment.ident.to_string());
    if matches!(
        name.as_deref(),
        Some("matches" | "assert" | "assert_matches")
    ) {
        let tokens = node.tokens.to_string();
        if tokens.contains("EditorAction") || tokens.contains("ActionRequested") {
            visitor.reject(
                node.span(),
                name.unwrap_or_else(|| "action assertion".to_string()),
            );
        }
    }
}
