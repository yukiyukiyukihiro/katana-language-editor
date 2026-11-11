use super::TestDriverVisitor;
use syn::ext::IdentExt;
use syn::parse::Parser;
use syn::visit::Visit;

impl TestDriverVisitor {
    pub(super) fn scan_macro(&mut self, mac: &syn::Macro) {
        let Some(last) = mac.path.segments.last() else {
            return;
        };
        let name = last.ident.unraw().to_string();
        if !self.is_observation_macro(mac, &name) {
            self.reject(&last.ident, "unknown or shadowed macro is opaque");
            return;
        }
        if name == "matches" {
            self.scan_matches(mac);
            return;
        }
        let parser = syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated;
        match parser.parse2(mac.tokens.clone()) {
            Ok(expressions) => {
                for expression in &expressions {
                    self.visit_expr(expression);
                }
            }
            Err(_) => self.reject(&last.ident, "macro input is outside expression grammar"),
        }
    }

    fn scan_matches(&mut self, mac: &syn::Macro) {
        match syn::parse2::<super::matches::MatchesInput>(mac.tokens.clone()) {
            Ok(input) => {
                self.visit_expr(&input.value);
                self.visit_pat(&input.pattern);
                if let Some(guard) = &input.guard {
                    self.visit_expr(guard);
                }
            }
            Err(_) => {
                if let Some(last) = mac.path.segments.last() {
                    self.reject(&last.ident, "matches input is outside pattern grammar");
                }
            }
        }
    }

    fn is_observation_macro(&self, mac: &syn::Macro, name: &str) -> bool {
        let path = mac
            .path
            .segments
            .iter()
            .map(|part| part.ident.unraw().to_string())
            .collect::<Vec<_>>();
        matches!(
            name,
            "assert" | "assert_eq" | "assert_ne" | "format" | "vec" | "matches"
        ) && !self.origins.reserved_macro(name)
            && !self.scope.binds(name)
            && (path.len() == 1 || (path.len() == 2 && path[0] == "std"))
    }
}
