use proc_macro2::Span;
use syn::PathSegment;

use super::super::ast_resolution::path_to_symbol;
use super::super::lexical_resolver::LexicalResolution;
use super::super::model::LexicalResolutionStatus;
use super::super::path_resolution::resolve_module_path;
use super::SourceClosureVisitor;

impl<'a> SourceClosureVisitor<'a> {
    pub(crate) fn record_call_target(&mut self, path: &syn::Path, span: Span) {
        let symbol = path_to_symbol(
            &path
                .segments
                .iter()
                .map(|segment| segment.ident.to_string())
                .collect::<Vec<_>>(),
        );
        let segments = path.segments.iter().cloned().collect::<Vec<_>>();
        let resolution = self.resolve_segments(&segments);
        self.record_resolution("call", &symbol, resolution, span);
        self.recorded_call_spans.insert(Self::span_key(span));
    }

    pub(crate) fn resolve_module(&self, module: &str) -> Option<std::path::PathBuf> {
        resolve_module_path(self.katana_root, self.current_path, module)
    }

    pub(crate) fn resolve_import(&self, path: &[String]) -> LexicalResolution {
        self.resolve_name_segments(path)
    }

    pub(crate) fn has_import_alias(&self, name: &str) -> bool {
        self.lexical_resolver
            .as_ref()
            .is_some_and(|resolver| resolver.has_alias(name))
    }

    pub(crate) fn record_resolution(
        &mut self,
        kind: &str,
        symbol: &str,
        resolution: LexicalResolution,
        span: Span,
    ) {
        let (status, reason) = match resolution {
            LexicalResolution::Local(path) => {
                return self.record_resolved_edge_with_resolution(
                    kind,
                    symbol,
                    Some(path),
                    LexicalResolutionStatus::Local,
                    span,
                );
            }
            LexicalResolution::Unresolved { reason } => {
                (LexicalResolutionStatus::Unresolved, reason)
            }
            LexicalResolution::Ambiguous { candidates } => (
                LexicalResolutionStatus::Ambiguous,
                describe_ambiguous_candidates(&candidates),
            ),
            LexicalResolution::AmbiguousAlias { alias } => (
                LexicalResolutionStatus::AmbiguousAlias,
                format!("ambiguous lexical import alias `{alias}`"),
            ),
        };
        self.record_unresolved_edge_with_resolution(
            kind,
            &format!("{symbol} ({reason})"),
            Some(status),
            span,
        );
    }

    fn resolve_segments(&self, segments: &[PathSegment]) -> LexicalResolution {
        let names = segments
            .iter()
            .map(|segment| segment.ident.to_string())
            .collect::<Vec<_>>();
        self.resolve_name_segments(&names)
    }

    fn resolve_name_segments(&self, names: &[String]) -> LexicalResolution {
        self.lexical_resolver.as_ref().map_or_else(
            || LexicalResolution::Unresolved {
                reason: "lexical resolver was not initialized".to_string(),
            },
            |resolver| {
                resolver.resolve_with_impl(
                    self.katana_root,
                    self.current_path,
                    names,
                    self.current_impl_type().as_deref(),
                    self.current_impl_is_inherent(),
                    self.current_inherent_members(),
                )
            },
        )
    }
}

fn describe_ambiguous_candidates(candidates: &[std::path::PathBuf]) -> String {
    let paths = candidates
        .iter()
        .map(|candidate| candidate.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    format!("ambiguous local source candidates: {paths}")
}

#[cfg(test)]
#[path = "resolution_tests.rs"]
mod tests;
