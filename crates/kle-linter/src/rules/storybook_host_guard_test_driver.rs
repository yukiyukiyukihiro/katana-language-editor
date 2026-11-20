use crate::diagnostics::Violation;
use crate::span::SpanOps;
use std::path::{Path, PathBuf};
use syn::ext::IdentExt;
use syn::visit::Visit;

use super::patterns;
use crate::rules::host_origin_resolution as roots;
#[path = "storybook_host_guard_test_derives.rs"]
mod derives;
#[path = "storybook_host_guard_test_macros.rs"]
mod macros;
#[path = "storybook_host_guard_test_matches.rs"]
mod matches;
#[path = "storybook_host_guard_test_pass_shape.rs"]
mod pass_shape;
#[path = "storybook_host_guard_test_policy.rs"]
mod policy;
#[path = "storybook_host_guard_test_render_shape.rs"]
mod render_shape;
#[path = "storybook_host_guard_test_scope.rs"]
mod scope;
#[path = "storybook_host_guard_test_ui.rs"]
mod ui;
#[path = "storybook_host_guard_test_driver_visit.rs"]
mod visit;

pub(super) fn is_strict_test_driver_file(file: &syn::File) -> bool {
    let mut cfg = file
        .attrs
        .iter()
        .filter(|attribute| attribute.path().is_ident("cfg"));
    let Some(attribute) = cfg.next() else {
        return false;
    };
    if cfg.next().is_some() || !matches!(attribute.style, syn::AttrStyle::Inner(_)) {
        return false;
    }
    let syn::Meta::List(list) = &attribute.meta else {
        return false;
    };
    matches!(syn::parse2::<syn::Meta>(list.tokens.clone()),
        Ok(syn::Meta::Path(path)) if path.is_ident("test"))
}

pub(super) fn scan(path: &Path, file: &syn::File) -> Vec<Violation> {
    let origins = roots::Origins::from_file(file);
    let unit_enum_derives = derives::collect(file, &origins);
    let mut visitor = TestDriverVisitor {
        path: path.to_path_buf(),
        origins,
        unit_enum_derives,
        scope: scope::Scope::default(),
        function_depth: 0,
        violations: Vec::new(),
    };
    visitor.visit_file(file);
    visitor.violations
}

struct TestDriverVisitor {
    path: PathBuf,
    origins: roots::Origins,
    unit_enum_derives: Vec<(usize, usize)>,
    scope: scope::Scope,
    function_depth: usize,
    violations: Vec<Violation>,
}

impl TestDriverVisitor {
    fn reject(&mut self, ident: &syn::Ident, message: &str) {
        let location = SpanOps::start(ident.span());
        self.violations.push(Violation::new(
            self.path.clone(), location.line, location.column,
            "storybook-host-ui-duplication",
            format!("independent-storybook-host test driver requires canonical KUC input/AX observation; {message}: `{}`.", ident.unraw()),
        ));
    }

    fn check_path(&mut self, path: &syn::Path) {
        let names = path
            .segments
            .iter()
            .map(|part| part.ident.unraw().to_string())
            .collect::<Vec<_>>();
        let Some(first) = path.segments.first() else {
            return;
        };
        let canonical = self.origins.resolve(path);
        let parts = canonical.as_deref().unwrap_or(&names);
        self.check_adapter_render_reference(parts, &first.ident);
        if let Some(message) = policy::path_error(parts) {
            self.reject(&first.ident, message);
        }
        if canonical.is_none() && names.iter().any(|name| name == "egui") {
            self.reject(&first.ident, "shadowed UI origin");
        }
    }

    fn check_adapter_render_reference(&mut self, parts: &[String], ident: &syn::Ident) {
        if parts.last().is_some_and(|part| {
            matches!(
                part.as_str(),
                "show_current_unforwarded" | "show_with_closed_frame"
            )
        }) {
            self.reject(ident, "unscoped adapter rendering reference");
        }
    }

    fn check_definition(&mut self, ident: &syn::Ident) {
        let name = ident.unraw().to_string();
        if patterns::is_widget_type(&name)
            || patterns::is_renderer_definition(&name)
            || matches!(name.to_ascii_lowercase().as_str(), "label" | "textedit")
        {
            self.reject(ident, "local widget/renderer/font/raster definition");
        }
    }

    fn check_type_definition(&mut self, ident: &syn::Ident) {
        if policy::widget_definition(&ident.unraw().to_string()) {
            self.reject(ident, "local widget definition");
        } else {
            self.check_definition(ident);
        }
    }

    fn enter_function(&mut self, sig: &syn::Signature, block: &syn::Block) -> scope::Scope {
        self.function_depth += 1;
        let outer = std::mem::replace(&mut self.scope, scope::Scope::new(sig, block));
        self.scope.canonical_run = self.canonical_run(block);
        let shared_render = self.path.ends_with("support/render.rs") && sig.ident == "render";
        if self.scope.canonical_run.is_none() && (shared_render || !self.is_driver_block(block)) {
            self.check_definition(&sig.ident);
        }
        outer
    }
}
