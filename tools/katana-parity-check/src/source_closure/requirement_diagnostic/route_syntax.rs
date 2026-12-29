use proc_macro2::{Span, TokenStream};

pub(in crate::source_closure) fn tokens(text: &str) -> Result<String, String> {
    text.parse::<TokenStream>()
        .map(|tokens| tokens.to_string())
        .map_err(|error| error.to_string())
}

pub(super) fn source_tokens(span: Span) -> Result<String, String> {
    let location = span.start();
    let text = span.source_text().ok_or_else(|| {
        format!(
            "source unavailable at {}:{}",
            location.line,
            location.column + 1
        )
    })?;
    tokens(&text).map_err(|error| {
        format!(
            "invalid tokens at {}:{}: {error}",
            location.line,
            location.column + 1
        )
    })
}

pub(super) fn matches_tokens(span: Span, expected: &str) -> Result<bool, String> {
    let pattern = tokens(expected).map_err(|error| format!("invalid route pattern: {error}"))?;
    Ok(source_tokens(span)? == pattern)
}

/* WHY: syn の Visit は Result を返せないので、最初の解析失敗を照合結果より先に返す。 */
#[derive(Default)]
pub(super) struct TokenScan {
    failure: Option<String>,
}

impl TokenScan {
    pub(super) fn matches(&mut self, span: Span, expected: &str) -> bool {
        if self.failure.is_some() {
            return false;
        }
        match matches_tokens(span, expected) {
            Ok(matched) => matched,
            Err(error) => {
                self.failure = Some(error);
                false
            }
        }
    }

    pub(super) fn finish(self) -> Result<(), String> {
        match self.failure {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }
}

pub(super) fn method<'a>(file: &'a syn::File, name: &str) -> Result<&'a syn::ImplItemFn, String> {
    let methods = file
        .items
        .iter()
        .filter_map(|item| match item {
            syn::Item::Impl(item) => Some(item),
            _ => None,
        })
        .flat_map(|item| item.items.iter())
        .filter_map(|item| match item {
            syn::ImplItem::Fn(method) if method.sig.ident == name => Some(method),
            _ => None,
        })
        .collect::<Vec<_>>();
    match methods.as_slice() {
        [method] => Ok(method),
        _ => Err(format!(
            "expected one method {name}, found {}",
            methods.len()
        )),
    }
}

#[cfg(test)]
mod tests {
    use super::{TokenScan, matches_tokens};
    use syn::spanned::Spanned;

    #[test]
    fn valid_mismatch_is_not_a_parser_failure() -> Result<(), String> {
        let expression = syn::parse_str::<syn::Expr>("self.run(x)").map_err(|e| e.to_string())?;
        assert!(matches_tokens(expression.span(), "self . run ( x )")?);
        assert!(!matches_tokens(expression.span(), "self.run(y)")?);
        assert!(matches_tokens(proc_macro2::Span::call_site(), "x").is_err());
        Ok(())
    }

    #[test]
    fn visit_rejects_a_match_after_an_invalid_pattern() -> Result<(), String> {
        let expression = syn::parse_str::<syn::Expr>("value").map_err(|e| e.to_string())?;
        let mut scan = TokenScan::default();
        assert!(!scan.matches(expression.span(), "unclosed("));
        assert!(!scan.matches(expression.span(), "value"));
        let error = scan.finish().err().ok_or("lost pattern error")?;
        assert!(error.contains("invalid route pattern"));
        Ok(())
    }
}
