use crate::diagnostics::Violation;
use crate::span::SpanOps;
use std::path::PathBuf;
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::visit::Visit;

use super::origins;

const RULE: &str = "ui-direct-host-origin";
const MESSAGE: &str = "UI production must use the root-bound Host effect entrypoints; direct Host batch origins are reserved for pure Host code.";

pub(super) struct Visitor {
    file: PathBuf,
    origins: origins::Origins,
    block_origins: Vec<origins::Origins>,
    pub(super) violations: Vec<Violation>,
}

impl Visitor {
    pub(super) fn new(file: PathBuf, origins: origins::Origins) -> Self {
        Self {
            file,
            origins,
            block_origins: Vec::new(),
            violations: Vec::new(),
        }
    }

    fn reject(&mut self, span: proc_macro2::Span, found: &str) {
        let location = SpanOps::start(span);
        self.violations.push(Violation::new(
            self.file.clone(),
            location.line,
            location.column,
            RULE,
            format!("{MESSAGE} forbidden `{found}`."),
        ));
    }

    fn check_path(&mut self, path: &syn::ExprPath) {
        let Some(resolved) = self.resolve_path(path) else {
            return;
        };
        if let Some(found) = direct_entrypoint(&resolved) {
            self.reject(path.path.span(), found);
        }
    }

    fn resolve_path(&self, expression: &syn::ExprPath) -> Option<Vec<String>> {
        let Some(qself) = &expression.qself else {
            return self.resolve(&expression.path);
        };
        if qself.as_token.is_some() || qself.position != 0 {
            return None;
        }
        let syn::Type::Path(ty) = qself.ty.as_ref() else {
            return None;
        };
        if ty.qself.is_some() {
            return None;
        }
        let mut resolved = self.resolve(&ty.path)?;
        resolved.extend(
            expression
                .path
                .segments
                .iter()
                .map(|segment| segment.ident.unraw().to_string()),
        );
        Some(resolved)
    }

    fn resolve(&self, path: &syn::Path) -> Option<Vec<String>> {
        let name = path.segments.first()?.ident.unraw().to_string();
        for origins in self.block_origins.iter().rev() {
            if origins.defines_name(&name) {
                return origins.resolve(path);
            }
        }
        self.origins.resolve(path)
    }
}

fn direct_entrypoint(path: &[String]) -> Option<&'static str> {
    const APPLY: &[&str] = &["crate", "effects", "HostEffectApplier", "apply_batch"];
    const OPTIONS: &[&str] = &["crate", "effects", "BatchOptions", "new"];
    const PRIVATE_OPTIONS: &[&str] = &[
        "crate",
        "effects",
        "transaction",
        "options",
        "BatchOptions",
        "new",
    ];
    if path.iter().map(String::as_str).eq(APPLY.iter().copied()) {
        Some("HostEffectApplier::apply_batch")
    } else if [OPTIONS, PRIVATE_OPTIONS].iter().any(|candidate| {
        path.iter()
            .map(String::as_str)
            .eq(candidate.iter().copied())
    }) {
        Some("BatchOptions::new")
    } else {
        None
    }
}

fn block_origins(block: &syn::Block) -> origins::Origins {
    let items = block
        .stmts
        .iter()
        .filter_map(|statement| match statement {
            syn::Stmt::Item(item) => Some(item.clone()),
            _ => None,
        })
        .collect();
    origins::Origins::from_file(&syn::File {
        shebang: None,
        frontmatter: None,
        attrs: Vec::new(),
        items,
    })
}

fn is_cfg_test(attributes: &[syn::Attribute]) -> bool {
    attributes.iter().any(|attribute| {
        attribute.path().is_ident("cfg")
            && matches!(&attribute.meta, syn::Meta::List(list)
                if matches!(syn::parse2::<syn::Meta>(list.tokens.clone()),
                    Ok(syn::Meta::Path(path)) if path.is_ident("test")))
    })
}

impl<'ast> Visit<'ast> for Visitor {
    fn visit_expr_path(&mut self, node: &'ast syn::ExprPath) {
        self.check_path(node);
        syn::visit::visit_expr_path(self, node);
    }

    fn visit_item_fn(&mut self, node: &'ast syn::ItemFn) {
        if !is_cfg_test(&node.attrs) {
            syn::visit::visit_item_fn(self, node);
        }
    }

    fn visit_impl_item_fn(&mut self, node: &'ast syn::ImplItemFn) {
        if !is_cfg_test(&node.attrs) {
            syn::visit::visit_impl_item_fn(self, node);
        }
    }

    fn visit_item_mod(&mut self, node: &'ast syn::ItemMod) {
        if !is_cfg_test(&node.attrs) {
            syn::visit::visit_item_mod(self, node);
        }
    }

    fn visit_block(&mut self, node: &'ast syn::Block) {
        self.block_origins.push(block_origins(node));
        syn::visit::visit_block(self, node);
        self.block_origins.pop();
    }
}
