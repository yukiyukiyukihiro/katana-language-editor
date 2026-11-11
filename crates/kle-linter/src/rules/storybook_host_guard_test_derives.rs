use super::roots::Origins;
use syn::parse::Parser;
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
    let parser = syn::punctuated::Punctuated::<syn::Path, syn::Token![,]>::parse_terminated;
    let Ok(paths) = parser.parse2(list.tokens.clone()) else {
        return false;
    };
    !paths.is_empty()
        && paths.iter().all(|path| {
            path.get_ident().is_some_and(|ident| {
                matches!(ident.to_string().as_str(), "Clone" | "Copy")
                    && !origins.reserved_macro(&ident.to_string())
            })
        })
}
