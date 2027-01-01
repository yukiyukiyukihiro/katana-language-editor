use std::path::Path;

use syn::spanned::Spanned;

use super::{
    command_dispatch::match_action,
    inventory::syntax::unique_impl_method,
    shortcut_arbitration::{ShortcutRule, fixed_text, ordered_statements, rule, tokens},
};
use crate::source_closure::requirement_reference_catalog::source_text::SourceText;

#[path = "document_search_source.rs"]
mod expected;
#[path = "document_search_navigation.rs"]
mod navigation;

const DISPATCH: &str = "crates/katana-ui/src/app/action/dispatch_secondary.rs";
const ARM_PATTERNS: &[&str] = &[
    "AppAction::OpenDocSearch",
    "AppAction::ToggleDocSearch",
    "AppAction::DocSearchQueryChanged",
    "AppAction::DocSearchNext",
    "AppAction::DocSearchPrev",
];

struct SearchMethod<'a> {
    path: &'static str,
    owner: &'static str,
    implementation_trait: Option<&'static str>,
    method: &'static str,
    requirements: &'static [&'static str],
    statements: &'a [&'a str],
    suffix: bool,
}

const METHODS: &[SearchMethod<'static>] = &[
    SearchMethod {
        path: "crates/katana-ui/src/views/app_frame/tab_toolbar.rs",
        owner: "TabToolbar",
        implementation_trait: None,
        method: "render_document_toolbar",
        requirements: &["search.open-focus", "search.query-filter"],
        statements: expected::TOOLBAR,
        suffix: true,
    },
    SearchMethod {
        path: "crates/katana-ui/src/views/top_bar/search.rs",
        owner: "DocSearchBar",
        implementation_trait: None,
        method: "render_content",
        requirements: &["search.open-focus", "search.query-filter"],
        statements: expected::RENDER,
        suffix: true,
    },
    SearchMethod {
        path: "crates/katana-ui/src/views/top_bar/search_logic.rs",
        owner: "SearchLogic",
        implementation_trait: None,
        method: "handle_input_events",
        requirements: &[
            "search.open-focus",
            "search.query-filter",
            "search.next-enter",
            "search.previous-shift-enter",
            "search.next-arrow-down-focused",
            "search.previous-arrow-up-focused",
            "search.escape-lost-focus-close",
            "search.escape-focused-no-close",
        ],
        statements: expected::INPUT,
        suffix: false,
    },
    SearchMethod {
        path: "crates/katana-ui/src/shell/mod.rs",
        owner: "KatanaApp",
        implementation_trait: None,
        method: "trigger_action",
        requirements: &["search.toggle-open"],
        statements: &["self.pending_action = action;"],
        suffix: false,
    },
    SearchMethod {
        path: "crates/katana-ui/src/app/action/process_helpers.rs",
        owner: "KatanaApp",
        implementation_trait: None,
        method: "handle_action_doc_search_changed",
        requirements: &["search.query-filter", "search.editor-scroll"],
        statements: expected::QUERY_CHANGED,
        suffix: false,
    },
    SearchMethod {
        path: "crates/katana-ui/src/app/doc_search.rs",
        owner: "KatanaApp",
        implementation_trait: Some("DocSearchRefresh"),
        method: "refresh_doc_search_matches",
        requirements: &[
            "search.query-empty",
            "search.query-filter",
            "search.query-nonempty-no-result",
        ],
        statements: expected::REFRESH,
        suffix: false,
    },
    SearchMethod {
        path: "crates/katana-ui/src/app/doc_search.rs",
        owner: "DocSearchOps",
        implementation_trait: None,
        method: "compute_matches",
        requirements: &[
            "search.query-empty",
            "search.query-filter",
            "search.query-nonempty-no-result",
        ],
        statements: expected::COMPUTE,
        suffix: false,
    },
];

pub(super) fn capture(root: &Path) -> Result<Vec<ShortcutRule>, String> {
    let mut routes = vec![dispatch(&fixed_text(root, DISPATCH)?)?];
    for method in METHODS {
        routes.push(capture_method(method, &fixed_text(root, method.path)?)?);
    }
    routes.extend(navigation::capture(root)?);
    Ok(routes)
}

fn dispatch(text: &str) -> Result<ShortcutRule, String> {
    let method = "dispatch_secondary";
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let dispatch = match_action(&syntax, method)?;
    let patterns = ARM_PATTERNS
        .iter()
        .map(|raw| tokens(raw))
        .collect::<Result<Vec<_>, _>>()?;
    let mut arms = Vec::new();
    for arm in &dispatch.arms {
        if patterns.contains(&tokens(&source.evidence(arm.pat.span())?.raw)?) {
            arms.push(source.evidence(arm.span())?);
        }
    }
    rule(
        DISPATCH,
        text,
        method,
        arms,
        expected::ARMS,
        &[
            "search.open-command",
            "search.toggle-open",
            "search.toggle-close",
            "search.query-filter",
            "search.next-wrap",
            "search.previous-wrap",
        ],
    )
}

fn capture_method(spec: &SearchMethod<'_>, text: &str) -> Result<ShortcutRule, String> {
    let syntax = syn::parse_file(text).map_err(|error| error.to_string())?;
    let source = SourceText::new(text, &syntax)?;
    let method = unique_impl_method(&syntax, spec.owner, spec.implementation_trait, spec.method)?;
    let statements = ordered_statements(&source, &method.block)?;
    let skip = if spec.suffix {
        statements.len().saturating_sub(spec.statements.len())
    } else {
        0
    };
    rule(
        spec.path,
        text,
        spec.method,
        statements.into_iter().skip(skip).collect(),
        spec.statements,
        spec.requirements,
    )
}

#[cfg(test)]
#[path = "document_search_tests.rs"]
mod tests;
