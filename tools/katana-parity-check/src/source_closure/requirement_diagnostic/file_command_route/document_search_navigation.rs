use std::path::Path;

use super::{SearchMethod, ShortcutRule, capture_method, fixed_text};

#[path = "document_search_navigation_source.rs"]
mod expected;
#[path = "document_search_preview.rs"]
mod preview;
#[cfg(test)]
#[path = "document_search_navigation_tests.rs"]
mod tests;

const SEARCH_BAR: &str = "crates/katana-ui/src/views/top_bar/search.rs";
const HELPERS: &str = "crates/katana-ui/src/app/action/process_helpers.rs";
const MATCHES: &str = "crates/katana-ui/src/app/doc_search.rs";
const BUTTONS: SearchMethod<'static> = SearchMethod {
    path: SEARCH_BAR,
    owner: "DocSearchBar",
    implementation_trait: None,
    method: "render_nav_buttons",
    requirements: &[
        "search.next-button",
        "search.previous-button",
        "search.navigation-no-match",
    ],
    statements: expected::BUTTONS,
    suffix: false,
};
pub(super) fn capture(root: &Path) -> Result<Vec<ShortcutRule>, String> {
    let mut routes = vec![capture_method(&BUTTONS, &fixed_text(root, SEARCH_BAR)?)?];
    let helpers = fixed_text(root, HELPERS)?;
    let matches = fixed_text(root, MATCHES)?;
    routes.push(capture_handler(
        &helpers,
        "handle_action_doc_search_next",
        "navigate_next",
    )?);
    routes.push(capture_handler(
        &helpers,
        "handle_action_doc_search_prev",
        "navigate_prev",
    )?);
    routes.push(capture_movement(
        &matches,
        "navigate_next",
        "1",
        &["search.next-wrap", "search.navigation-no-match"],
    )?);
    routes.push(capture_movement(
        &matches,
        "navigate_prev",
        "len - 1",
        &["search.previous-wrap", "search.navigation-no-match"],
    )?);
    routes.extend(preview::capture(root)?);
    Ok(routes)
}

fn capture_handler(
    text: &str,
    handler: &'static str,
    movement: &str,
) -> Result<ShortcutRule, String> {
    let handler_branch = format!(
        "{}{}{}",
        expected::HANDLER_START,
        movement,
        expected::HANDLER_END
    );
    capture_method(
        &SearchMethod {
            path: HELPERS,
            owner: "KatanaApp",
            implementation_trait: None,
            method: handler,
            requirements: &[
                "search.editor-scroll",
                "search.preview-scroll",
                "search.navigation-no-match",
            ],
            statements: &[expected::ACTIVE_DOCUMENT, &handler_branch],
            suffix: false,
        },
        text,
    )
}

fn capture_movement(
    text: &str,
    movement: &'static str,
    offset: &str,
    requirements: &'static [&'static str],
) -> Result<ShortcutRule, String> {
    let index = format!("let new_index = (current_index + {offset}) % len;");
    capture_method(
        &SearchMethod {
            path: MATCHES,
            owner: "DocSearchOps",
            implementation_trait: None,
            method: movement,
            requirements,
            statements: &[
                expected::EMPTY,
                "let len = matches.len();",
                &index,
                expected::SELECT,
                expected::LINE,
                expected::RESULT,
            ],
            suffix: false,
        },
        text,
    )
}
