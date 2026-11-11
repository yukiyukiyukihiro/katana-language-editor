use proc_macro2::Span;
use syn::spanned::Spanned;

const EVENT_FILTER_SOURCE: &str = "src/data/input/event_filter.rs";

pub(super) fn matches_span(path: &str, syntax: &syn::File) -> Result<Option<Span>, String> {
    if path != EVENT_FILTER_SOURCE {
        return Ok(None);
    }
    let mut methods = syntax
        .items
        .iter()
        .filter_map(event_filter_impl)
        .flat_map(|item| &item.items)
        .filter_map(public_matches_method);
    let method = methods.next();
    if methods.next().is_some() {
        return Err("ambiguous authenticated egui definition: EventFilter::matches".into());
    }
    Ok(method.map(Spanned::span))
}

fn event_filter_impl(item: &syn::Item) -> Option<&syn::ItemImpl> {
    let syn::Item::Impl(item) = item else {
        return None;
    };
    let syn::Type::Path(owner) = item.self_ty.as_ref() else {
        return None;
    };
    (item.trait_.is_none() && owner.qself.is_none() && owner.path.is_ident("EventFilter"))
        .then_some(item)
}

fn public_matches_method(item: &syn::ImplItem) -> Option<&syn::ImplItemFn> {
    let syn::ImplItem::Fn(item) = item else {
        return None;
    };
    (item.sig.ident == "matches" && matches!(item.vis, syn::Visibility::Public(_))).then_some(item)
}

#[cfg(test)]
mod tests {
    use super::{EVENT_FILTER_SOURCE, matches_span};

    #[test]
    fn only_the_fixed_module_and_inherent_public_method_are_eligible() -> Result<(), String> {
        let syntax = syn::parse_str(
            "
            impl AnotherType { pub fn matches(&self) {} }
            impl Alternative for EventFilter { fn matches(&self) {} }
            impl EventFilter { pub fn matches(&self) {} }
        ",
        )
        .map_err(|error| error.to_string())?;
        assert!(matches_span(EVENT_FILTER_SOURCE, &syntax)?.is_some());
        assert!(matches_span("src/unrelated.rs", &syntax)?.is_none());
        let ambiguous = syn::parse_str(
            "
            impl EventFilter { pub fn matches(&self) {} }
            impl EventFilter { pub fn matches(&self) {} }
        ",
        )
        .map_err(|error| error.to_string())?;
        assert!(matches_span(EVENT_FILTER_SOURCE, &ambiguous).is_err());
        Ok(())
    }
}
