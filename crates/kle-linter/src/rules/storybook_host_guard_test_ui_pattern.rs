use syn::ext::IdentExt;

pub(super) fn node_name(closure: &syn::ExprClosure) -> Option<String> {
    let syn::Pat::Tuple(tuple) = closure.inputs.first()? else {
        return None;
    };
    if closure.inputs.len() != 1 || tuple.elems.len() != 2 || !tuple_head(tuple.elems.first()?) {
        return None;
    }
    let syn::Pat::Ident(node) = tuple.elems.last()? else {
        return None;
    };
    (node.subpat.is_none() && node.by_ref.is_none() && node.mutability.is_none())
        .then(|| node.ident.unraw().to_string())
}

fn tuple_head(pattern: &syn::Pat) -> bool {
    matches!(pattern, syn::Pat::Wild(_))
        || matches!(pattern, syn::Pat::Ident(binding)
            if binding.subpat.is_none() && binding.by_ref.is_none() && binding.mutability.is_none())
}
