use std::path::Path;

use super::{
    super::inventory::syntax::unique_impl_method, ShortcutRule, SourceText, fixed_text,
    ordered_statements, rule,
};

#[path = "markdown_authoring_cursor_route.rs"]
mod cursor_route;
#[path = "markdown_authoring_effect_source.rs"]
mod source;

const CURSOR: &[&str] = &["text.cursor-restore"];
const DIRTY: &[&str] = &["document.dirty-refresh"];

struct Method {
    path: &'static str,
    owner: &'static str,
    implementation_trait: Option<&'static str>,
    name: &'static str,
    requirements: &'static [&'static str],
    statements: &'static [&'static str],
}

const METHODS: &[Method] = &[
    Method {
        path: "crates/katana-ui/src/views/panels/editor/authoring_utils.rs",
        owner: "AuthoringUtils",
        implementation_trait: None,
        name: "wrap_inline",
        requirements: CURSOR,
        statements: source::WRAP,
    },
    Method {
        path: "crates/katana-ui/src/views/panels/editor/authoring_utils.rs",
        owner: "AuthoringUtils",
        implementation_trait: None,
        name: "prefix_line",
        requirements: CURSOR,
        statements: source::PREFIX,
    },
    Method {
        path: "crates/katana-ui/src/views/panels/editor/logic.rs",
        owner: "EditorLogicOps",
        implementation_trait: None,
        name: "apply_pending_cursor",
        requirements: CURSOR,
        statements: source::CURSOR_STATE,
    },
    Method {
        path: "crates/katana-ui/src/app/document.rs",
        owner: "KatanaApp",
        implementation_trait: Some("DocumentOps"),
        name: "handle_update_buffer",
        requirements: DIRTY,
        statements: source::UPDATE,
    },
    Method {
        path: "crates/katana-core/src/document.rs",
        owner: "Document",
        implementation_trait: None,
        name: "update_buffer",
        requirements: DIRTY,
        statements: source::DIRTY,
    },
    Method {
        path: "crates/katana-ui/src/views/panels/editor/ui.rs",
        owner: "EditorContent",
        implementation_trait: None,
        name: "new",
        requirements: CURSOR,
        statements: source::CONSTRUCTOR,
    },
];

pub(super) fn capture(root: &Path) -> Result<Vec<ShortcutRule>, String> {
    let mut rules = METHODS
        .iter()
        .map(|spec| method(spec, &fixed_text(root, spec.path)?))
        .collect::<Result<Vec<_>, _>>()?;
    rules.extend(cursor_route::capture(root)?);
    Ok(rules)
}

fn method(spec: &Method, text: &str) -> Result<ShortcutRule, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let definition = unique_impl_method(&syntax, spec.owner, spec.implementation_trait, spec.name)?;
    let statements = ordered_statements(&source, &definition.block)?;
    rule(
        spec.path,
        text,
        spec.name,
        statements,
        spec.statements,
        spec.requirements,
    )
}

#[cfg(test)]
#[path = "markdown_authoring_effect_tests.rs"]
mod tests;
