use crate::source_closure::requirement_reference_catalog::{
    model::SyntaxEvidence, source_text::SourceText,
};
use syn::{
    spanned::Spanned,
    visit::{self, Visit},
};

const SUPPORTED_CALLS: usize = 1;
const DIALOG_CALLS: usize = 2;

pub(super) fn collect(
    test: &syn::ItemFn,
    source: &SourceText<'_>,
) -> Result<Vec<SyntaxEvidence>, String> {
    let mut visitor = Calls {
        source,
        supported: Vec::new(),
        dialog: Vec::new(),
        error: None,
    };
    visitor.visit_item_fn(test);
    if let Some(error) = visitor.error {
        return Err(error);
    }
    if visitor.supported.len() != SUPPORTED_CALLS || visitor.dialog.len() != DIALOG_CALLS {
        return Err("test support exact call populations differ".into());
    }
    visitor.supported.extend(visitor.dialog);
    Ok(visitor.supported)
}

struct Calls<'a, 's> {
    source: &'a SourceText<'s>,
    supported: Vec<SyntaxEvidence>,
    dialog: Vec<SyntaxEvidence>,
    error: Option<String>,
}

impl<'ast> Visit<'ast> for Calls<'_, '_> {
    fn visit_macro(&mut self, node: &'ast syn::Macro) {
        if !node.path.is_ident("assert") {
            return;
        }
        match node.parse_body::<syn::Expr>() {
            Ok(expression) => self.visit_expr(&expression),
            Err(error) => self.error = Some(error.to_string()),
        }
    }

    fn visit_expr_call(&mut self, node: &'ast syn::ExprCall) {
        if let syn::Expr::Path(path) = node.func.as_ref() {
            let segments = path
                .path
                .segments
                .iter()
                .map(|part| part.ident.to_string())
                .collect::<Vec<_>>();
            let target = match segments.as_slice() {
                [owner, method] if owner == "FileOpenOps" && method == "supported_extensions" => {
                    Some(&mut self.supported)
                }
                [owner, method] if owner == "FileOpenOps" && method == "dialog_extensions" => {
                    Some(&mut self.dialog)
                }
                _ => None,
            };
            if let Some(target) = target {
                match self.source.evidence(node.span()) {
                    Ok(evidence) => target.push(evidence),
                    Err(error) => self.error = Some(error),
                }
            }
        }
        visit::visit_expr_call(self, node);
    }
}
