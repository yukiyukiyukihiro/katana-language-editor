use std::collections::BTreeSet;

use syn::{File, Item};

pub(super) fn unique_file<'a>(sources: &'a [(String, File)], path: &str) -> Option<&'a File> {
    let mut matches = sources.iter().filter(|(source, _)| source == path);
    let (_, found) = matches.next()?;
    matches.next().is_none().then_some(found)
}

pub(super) fn event_has_ime_payload(file: &File) -> bool {
    let Some(event) = unique_enum(file, "Event") else {
        return false;
    };
    let mut matching = event
        .variants
        .iter()
        .filter(|variant| variant.ident == "Ime");
    let Some(variant) = matching.next() else {
        return false;
    };
    let syn::Fields::Unnamed(fields) = &variant.fields else {
        return false;
    };
    matching.next().is_none()
        && fields.unnamed.len() == 1
        && fields.unnamed.first().is_some_and(|field| {
            matches!(&field.ty, syn::Type::Path(path)
                if path.qself.is_none() && path.path.is_ident("ImeEvent"))
        })
}

fn unique_enum<'a>(file: &'a File, name: &str) -> Option<&'a syn::ItemEnum> {
    let mut enums = file.items.iter().filter_map(|item| match item {
        Item::Enum(item) if item.ident == name => Some(item),
        _ => None,
    });
    let found = enums.next()?;
    enums.next().is_none().then_some(found)
}

pub(super) fn variants(file: &File, name: &str) -> Option<BTreeSet<String>> {
    let found = unique_enum(file, name)?;
    let variants: BTreeSet<String> = found
        .variants
        .iter()
        .map(|variant| variant.ident.to_string())
        .collect();
    (variants.len() == found.variants.len()).then_some(variants)
}
