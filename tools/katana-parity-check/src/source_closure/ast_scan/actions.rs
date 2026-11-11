use proc_macro2::Span;
use syn::spanned::Spanned;
use syn::{ItemEnum, Path as SynPath};

use super::super::ast_resolution::span_to_text;
use super::SourceClosureVisitor;

impl<'a> SourceClosureVisitor<'a> {
    pub(crate) fn record_app_action_definition(&mut self, node: &ItemEnum) {
        if node.ident != "AppAction" {
            return;
        }
        let enum_span = span_to_text(self.current_relative_path, &node.span());
        for variant in &node.variants {
            self.state.record_action_definition(
                self.current_relative_path,
                &self.current_symbol(),
                enum_span.clone(),
                variant.ident.to_string(),
                span_to_text(self.current_relative_path, &variant.span()),
            );
        }
    }

    pub(crate) fn record_app_action_construction(
        &mut self,
        path: &SynPath,
        span: Span,
        style: &str,
    ) {
        let Some(construction) = self.describe_action_path(path) else {
            return;
        };
        self.state
            .record_action_construction(super::super::scan_state::ActionConstruction {
                file: self.current_relative_path.to_string(),
                symbol: self.current_symbol(),
                span: span_to_text(self.current_relative_path, &span),
                syntax_path: construction.syntax_path,
                enum_name: construction.enum_name,
                variant: construction.variant,
                style: style.to_string(),
                unresolved_reason: construction.unresolved_reason,
                input_origin_candidates: self.input_origin_candidates(span),
            });
    }

    fn describe_action_path(&self, path: &SynPath) -> Option<ActionPath> {
        let segments = path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>();
        let first = segments.first()?;
        let absolute = path.leading_colon.is_some();
        let prefix = if absolute { "::" } else { "" };
        let syntax_path = format!("{prefix}{}", segments.join("::"));
        if first == "AppAction" {
            return Some(direct_action_path(syntax_path, &segments, absolute));
        }
        if self.has_import_alias(first) {
            let unresolved_reason = Some(format!(
                "imported AppAction-like construction path `{syntax_path}` is not proven to resolve to an indexed AppAction definition"
            ));
            return Some(ActionPath {
                syntax_path,
                enum_name: first.clone(),
                variant: segments.get(1).cloned(),
                unresolved_reason,
            });
        }
        qualified_action_path(syntax_path, &segments)
    }

    pub(crate) fn record_app_action_macro(&mut self, path: &SynPath, span: Span) {
        let before = self.state.action_constructions.len();
        self.record_app_action_construction(path, span, "macro");
        if let Some(construction) = self.state.action_constructions.get_mut(before) {
            let macro_reason = "macro construction cannot be proven from the unexpanded syn AST";
            construction.unresolved_reason = Some(
                construction
                    .unresolved_reason
                    .as_deref()
                    .filter(|reason| reason.starts_with("qualified AppAction construction path `"))
                    .map_or_else(
                        || format!("{}: {macro_reason}", construction.syntax_path),
                        |reason| format!("{reason}; {macro_reason}"),
                    ),
            );
        }
    }
}

struct ActionPath {
    syntax_path: String,
    enum_name: String,
    variant: Option<String>,
    unresolved_reason: Option<String>,
}

fn direct_action_path(syntax_path: String, segments: &[String], absolute: bool) -> ActionPath {
    let unresolved_reason = match segments {
        [_, _] if absolute => Some(format!(
            "absolute AppAction construction path `{syntax_path}` has no local enum proof"
        )),
        [_, _] => None,
        _ => Some("direct AppAction construction path does not name exactly one variant".into()),
    };
    ActionPath {
        syntax_path,
        enum_name: "AppAction".into(),
        variant: segments.get(1).cloned(),
        unresolved_reason,
    }
}

fn qualified_action_path(syntax_path: String, segments: &[String]) -> Option<ActionPath> {
    let [_, .., enum_segment, variant] = segments else {
        return None;
    };
    if enum_segment != "AppAction" {
        return None;
    }
    let unresolved_reason = Some(format!(
        "qualified AppAction construction path `{syntax_path}` is not proven to resolve to an indexed AppAction definition"
    ));
    Some(ActionPath {
        syntax_path,
        enum_name: "AppAction".into(),
        variant: Some(variant.clone()),
        unresolved_reason,
    })
}
