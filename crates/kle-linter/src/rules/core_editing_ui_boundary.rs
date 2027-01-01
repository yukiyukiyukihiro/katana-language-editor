use super::semantic_scope::{is_neutral_core_source, is_neutral_semantic};
use crate::diagnostics::{KleLintError, Violation};
use crate::span::SpanOps;
use crate::workspace::WorkspaceModel;
use std::path::PathBuf;
use syn::visit::Visit;

#[path = "core_editing_io_boundary.rs"]
mod io_boundary;
#[path = "core_editing_io_boundary_visit.rs"]
mod io_boundary_visit;
#[path = "core_editing_markdown_metadata.rs"]
mod markdown_metadata;
#[cfg(test)]
#[path = "core_editing_ui_selection_boundary_tests.rs"]
mod ui_selection_tests;

const RULE: &str = "core-editing-ui-boundary";
const MESSAGE: &str = "KLE core editing may contain document semantics only; UI, rendering, glyph, caret presentation, and IME geometry belong to KUC.";

pub(super) struct CoreEditingUiBoundaryRule;

impl CoreEditingUiBoundaryRule {
    pub(super) fn check(workspace: &WorkspaceModel) -> Result<Vec<Violation>, KleLintError> {
        let mut violations = Vec::new();
        for file in workspace.rust_files() {
            if is_neutral_core_source(file.path()) {
                let mut visitor = Visitor {
                    file: file.path().to_path_buf(),
                    violations: Vec::new(),
                    std_aliases: io_boundary::StdAliasScopes::default(),
                    semantic: is_neutral_semantic(file.path()),
                };
                visitor.visit_file(file.syntax());
                violations.extend(visitor.violations);
            }
        }
        Ok(violations)
    }
}

struct Visitor {
    file: PathBuf,
    violations: Vec<Violation>,
    std_aliases: io_boundary::StdAliasScopes,
    semantic: bool,
}

impl Visitor {
    fn reject(&mut self, span: proc_macro2::Span, name: &str) {
        let location = SpanOps::start(span);
        self.violations.push(Violation::new(
            self.file.clone(),
            location.line,
            location.column,
            RULE,
            format!("{MESSAGE} forbidden `{name}`."),
        ));
    }
}

fn is_ui_dependency(name: &str) -> bool {
    matches!(
        name,
        "egui"
            | "eframe"
            | "floem"
            | "katana_ui_core"
            | "katana_ui_core_egui_adapter"
            | "fontdb"
            | "resvg"
            | "tiny_skia"
            | "swash"
            | "fontdue"
            | "rustybuzz"
    )
}

const FORBIDDEN: &[&str] = &[
    "render",
    "paint",
    "glyph",
    "font",
    "ime",
    "caret",
    "texture",
    "raster",
    "viewport",
    "coordinate",
    "geometry",
    "layout",
    "widget",
    "button",
    "icon",
    "color",
    "visual",
    "keyboard",
    "focused",
    "hover",
    "hovered",
    "popup",
    "surface",
    "pos2",
    "rect",
    "accesskit",
];

fn is_forbidden_identifier(name: &str) -> bool {
    let tokens = identifier_tokens(name);
    tokens.iter().any(|token| is_forbidden_token(token)) || has_forbidden_phrase(&tokens)
}

fn is_forbidden_token(token: &str) -> bool {
    token == "ui" || FORBIDDEN.contains(&token)
}

fn has_forbidden_phrase(tokens: &[String]) -> bool {
    tokens.windows(2).any(|pair| {
        matches!(pair, [first, second] if (first == "hit" && matches!(second.as_str(), "test" | "target"))
            || (first == "screen" && second == "rect"))
            || matches!(pair, [first, second] if (first == "has" && second == "focus")
                || (first == "focus" && matches!(second.as_str(), "requested" | "retained" | "return")))
    })
}

fn identifier_tokens(name: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let chars: Vec<char> = name.chars().collect();
    for (index, ch) in chars.iter().copied().enumerate() {
        if !ch.is_ascii_alphanumeric() {
            push_token(&mut tokens, &mut current);
            continue;
        }
        if is_camel_boundary(&current, ch, chars.get(index + 1).copied()) {
            push_token(&mut tokens, &mut current);
        }
        current.push(ch);
    }
    push_token(&mut tokens, &mut current);
    tokens
}

fn push_token(tokens: &mut Vec<String>, current: &mut String) {
    if !current.is_empty() {
        tokens.push(std::mem::take(current).to_ascii_lowercase());
    }
}

fn is_camel_boundary(current: &str, ch: char, next: Option<char>) -> bool {
    ch.is_ascii_uppercase()
        && current.chars().last().is_some_and(|last| {
            last.is_ascii_lowercase()
                || last.is_ascii_digit()
                || (last.is_ascii_uppercase() && next.is_some_and(|next| next.is_ascii_lowercase()))
        })
}

#[cfg(test)]
#[path = "core_editing_ui_boundary_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "core_editing_ui_boundary_scope_tests.rs"]
mod scope_tests;

#[cfg(test)]
#[path = "core_query_history_boundary_tests.rs"]
mod query_history_tests;
