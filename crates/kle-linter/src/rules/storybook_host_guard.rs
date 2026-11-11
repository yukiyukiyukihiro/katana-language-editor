use crate::diagnostics::Violation;
use crate::span::SpanOps;
use crate::workspace::WorkspaceModel;
use std::collections::HashSet;
use std::path::PathBuf;
use syn::ext::IdentExt;
use syn::visit::Visit;

use super::super::architecture::STORYBOOK_HOST_CRATE;
#[path = "storybook_host_guard_component_aliases.rs"]
mod component_aliases;
#[path = "storybook_host_guard_component_macro.rs"]
mod component_macro;
#[path = "storybook_host_guard_component_paths.rs"]
mod component_paths;
#[path = "storybook_host_guard_origins.rs"]
mod origins;
#[path = "storybook_host_guard_patterns.rs"]
mod patterns;
#[path = "storybook_host_guard_test_driver.rs"]
mod test_driver;

const ROLE_NAME: &str = "independent-storybook-host";
const RULE: &str = "storybook-host-ui-duplication";

pub(super) fn check(workspace: &WorkspaceModel) -> Vec<Violation> {
    let root = workspace.root().join(STORYBOOK_HOST_CRATE).join("src");
    let mut violations = Vec::new();
    for file in workspace
        .rust_files()
        .iter()
        .filter(|file| file.is_under(&root))
    {
        if test_driver::is_strict_test_driver_file(file.syntax()) {
            violations.extend(test_driver::scan(file.path(), file.syntax()));
            continue;
        }
        let mut visitor = Visitor {
            file: file.path().to_path_buf(),
            violations: Vec::new(),
            origins: origins::DtoOrigins::from_file(file.syntax()),
            egui_aliases: component_aliases::kuc_egui_aliases(file.syntax()),
        };
        visitor.visit_file(file.syntax());
        violations.extend(visitor.violations);
    }
    violations
}

struct Visitor {
    file: PathBuf,
    violations: Vec<Violation>,
    origins: origins::DtoOrigins,
    egui_aliases: HashSet<String>,
}

impl Visitor {
    fn reject(&mut self, ident: &syn::Ident, message: &str) {
        let location = SpanOps::start(ident.span());
        self.violations.push(Violation::new(
            self.file.clone(),
            location.line,
            location.column,
            RULE,
            format!(
                "{ROLE_NAME} must delegate UI/rendering to KUC; {message}: `{}`.",
                ident.unraw()
            ),
        ));
    }

    fn check_dependency(&mut self, ident: &syn::Ident) {
        if patterns::FORBIDDEN_DEPENDENCIES.contains(&ident.unraw().to_string().as_str()) {
            self.reject(ident, "forbidden host dependency");
        }
    }

    fn check_widget_type(&mut self, ident: &syn::Ident) {
        if ident.unraw() == "Label" || patterns::is_widget_type(&ident.unraw().to_string()) {
            self.reject(ident, "egui widget or rendering type");
        }
    }

    fn check_renderer_definition(&mut self, ident: &syn::Ident) {
        if patterns::is_renderer_definition(&ident.unraw().to_string()) {
            self.reject(
                ident,
                "local renderer, rasterizer, font, or hit-test implementation",
            );
        }
    }
}

impl<'ast> Visit<'ast> for Visitor {
    fn visit_ident(&mut self, ident: &'ast syn::Ident) {
        self.check_dependency(ident);
        syn::visit::visit_ident(self, ident);
    }

    fn visit_use_tree(&mut self, tree: &'ast syn::UseTree) {
        patterns::visit_use_tree(self, tree, &mut Vec::new());
    }

    fn visit_path(&mut self, path: &'ast syn::Path) {
        let segments = path
            .segments
            .iter()
            .map(|segment| segment.ident.clone())
            .collect::<Vec<_>>();
        self.check_path_segments(&segments);
        syn::visit::visit_path(self, path);
    }

    fn visit_item_fn(&mut self, item: &'ast syn::ItemFn) {
        self.check_renderer_definition(&item.sig.ident);
        syn::visit::visit_item_fn(self, item);
    }

    fn visit_impl_item_fn(&mut self, item: &'ast syn::ImplItemFn) {
        self.check_renderer_definition(&item.sig.ident);
        syn::visit::visit_impl_item_fn(self, item);
    }

    fn visit_item_struct(&mut self, item: &'ast syn::ItemStruct) {
        self.check_widget_type(&item.ident);
        self.check_renderer_definition(&item.ident);
        syn::visit::visit_item_struct(self, item);
    }

    fn visit_item_enum(&mut self, item: &'ast syn::ItemEnum) {
        self.check_widget_type(&item.ident);
        self.check_renderer_definition(&item.ident);
        syn::visit::visit_item_enum(self, item);
    }

    fn visit_item_type(&mut self, item: &'ast syn::ItemType) {
        self.check_widget_type(&item.ident);
        self.check_renderer_definition(&item.ident);
        syn::visit::visit_item_type(self, item);
    }

    fn visit_item_trait(&mut self, item: &'ast syn::ItemTrait) {
        self.check_widget_type(&item.ident);
        self.check_renderer_definition(&item.ident);
        syn::visit::visit_item_trait(self, item);
    }

    fn visit_item_union(&mut self, item: &'ast syn::ItemUnion) {
        self.check_widget_type(&item.ident);
        self.check_renderer_definition(&item.ident);
        syn::visit::visit_item_union(self, item);
    }

    fn visit_expr_method_call(&mut self, call: &'ast syn::ExprMethodCall) {
        let method = call.method.unraw().to_string();
        if matches!(method.as_str(), "show" | "run_ui")
            || patterns::FORBIDDEN_WIDGET_METHODS.contains(&method.as_str())
            || patterns::is_renderer_definition(&method)
            || (method == "label" && patterns::is_ui_receiver(&call.receiver))
        {
            self.reject(&call.method, "host widget method is forbidden");
        }
        syn::visit::visit_expr_method_call(self, call);
    }

    fn visit_item_macro(&mut self, item: &'ast syn::ItemMacro) {
        if item.mac.path.is_ident("macro_rules") {
            if let Some(ident) = &item.ident {
                self.reject(ident, "local macro definition is opaque");
            }
            return;
        }
        syn::visit::visit_item_macro(self, item);
    }

    fn visit_macro(&mut self, mac: &'ast syn::Macro) {
        self.visit_path(&mac.path);
        self.check_macro_tokens(mac.tokens.clone());
    }
}

#[cfg(test)]
#[path = "storybook_host_guard_tests.rs"]
mod tests;
