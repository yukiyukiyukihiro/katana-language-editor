pub(crate) enum Kind {
    Test,
    Harness,
}

impl Kind {
    pub(crate) fn select(self, source: &str, selector: &str) -> syn::Result<Option<syn::ItemFn>> {
        let file = syn::parse_file(source)?;
        let allow_frame = matches!(self, Self::Harness) && selector == "run_frame";
        Ok(file.items.into_iter().find_map(|item| {
            let syn::Item::Fn(function) = item else {
                return None;
            };
            let is_test = function
                .attrs
                .iter()
                .any(|attr| attr.path().is_ident("test"));
            (function.sig.ident == selector && (is_test || allow_frame)).then_some(function)
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::Kind;

    #[test]
    fn broken_source_missing_selector_and_frame_exceptions_are_distinct() -> syn::Result<()> {
        let source = "fn run_frame() {} #[test] fn example() {}";
        assert!(Kind::Test.select("fn incomplete(", "example").is_err());
        assert!(Kind::Test.select(source, "example")?.is_some());
        assert!(Kind::Test.select(source, "run_frame")?.is_none());
        assert!(Kind::Harness.select(source, "run_frame")?.is_some());
        assert!(Kind::Harness.select(source, "missing")?.is_none());
        Ok(())
    }
}
