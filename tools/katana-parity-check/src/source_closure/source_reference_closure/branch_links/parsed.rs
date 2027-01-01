pub(super) struct ParsedSource<'s> {
    source: &'s str,
    syntax: syn::File,
}

impl<'s> ParsedSource<'s> {
    pub(super) fn parse(source: &'s str) -> Result<Self, String> {
        let syntax = syn::parse_file(source).map_err(|error| error.to_string())?;
        Ok(Self { source, syntax })
    }

    pub(super) fn text(&self) -> &'s str {
        self.source
    }
    pub(super) fn syntax(&self) -> &syn::File {
        &self.syntax
    }
}
