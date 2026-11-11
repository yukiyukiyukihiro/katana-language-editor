use syn::Token;
use syn::parse::{Parse, ParseStream};

pub(super) struct MatchesInput {
    pub(super) value: syn::Expr,
    pub(super) pattern: syn::Pat,
    pub(super) guard: Option<syn::Expr>,
}

impl Parse for MatchesInput {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        let value = input.parse()?;
        input.parse::<Token![,]>()?;
        let pattern = syn::Pat::parse_multi_with_leading_vert(input)?;
        let guard = if input.peek(Token![if]) {
            input.parse::<Token![if]>()?;
            Some(input.parse()?)
        } else {
            None
        };
        input.parse::<Option<Token![,]>>()?;
        if !input.is_empty() {
            return Err(input.error("unexpected matches input"));
        }
        Ok(Self {
            value,
            pattern,
            guard,
        })
    }
}
