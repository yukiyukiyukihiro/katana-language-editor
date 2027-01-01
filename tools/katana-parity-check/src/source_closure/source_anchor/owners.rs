use syn::spanned::Spanned;

use super::spans::span_excerpt;

pub(super) fn impl_owner(source: &str, node: &syn::ItemImpl) -> Result<String, String> {
    let (_, self_type) = span_excerpt(source, node.self_ty.span())?;
    match &node.trait_ {
        Some((trait_path, _)) => {
            let (_, trait_path) = span_excerpt(source, trait_path.span())?;
            let polarity = if node.modifiers.polarity.is_some() {
                "!"
            } else {
                ""
            };
            Ok(format!("impl <{self_type} as {polarity}{trait_path}>"))
        }
        None => Ok(format!("impl {self_type}")),
    }
}
