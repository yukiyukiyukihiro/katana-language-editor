use super::roots::Origins;
use proc_macro2::TokenTree;
use syn::spanned::Spanned;

pub(super) fn collect(file: &syn::File, origins: &Origins) -> Vec<(usize, usize)> {
    let mut accepted = Vec::new();
    for item in &file.items {
        let syn::Item::Enum(item) = item else {
            continue;
        };
        if !item.variants.iter().all(|variant| {
            variant.attrs.is_empty()
                && matches!(variant.fields, syn::Fields::Unit)
                && variant.discriminant.is_none()
        }) {
            continue;
        }
        if !item
            .attrs
            .iter()
            .all(|attribute| allowed(attribute, origins))
        {
            continue;
        }
        accepted.extend(item.attrs.iter().map(span_key));
    }
    accepted
}

pub(super) fn span_key(attribute: &syn::Attribute) -> (usize, usize) {
    let start = attribute.span().start();
    (start.line, start.column)
}

fn allowed(attribute: &syn::Attribute, origins: &Origins) -> bool {
    if !attribute.path().is_ident("derive") || origins.reserved_macro("derive") {
        return false;
    }
    let syn::Meta::List(list) = &attribute.meta else {
        return false;
    };
    /* WHY: 許可するのは未修飾の Clone / Copy の単純な列だけ。 */
    let mut args = list.tokens.clone().into_iter();
    while let Some(token) = args.next() {
        let TokenTree::Ident(name) = token else {
            return false;
        };
        if !(name == "Clone" || name == "Copy") || origins.reserved_macro(&name.to_string()) {
            return false;
        }
        match args.next() {
            Some(TokenTree::Punct(punct)) if punct.as_char() == ',' => {}
            None => return true,
            _ => return false,
        }
    }
    !list.tokens.is_empty()
}
