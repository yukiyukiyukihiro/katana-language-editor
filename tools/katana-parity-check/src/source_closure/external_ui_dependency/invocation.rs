use std::collections::BTreeSet;
#[cfg(test)]
use std::fs;

#[path = "invocation/typed_calls.rs"]
mod typed_calls;
mod visitor;
pub(in crate::source_closure) use typed_calls::qualified_call_anchors;

#[cfg(test)]
mod tests;

use syn::visit::Visit;

use self::visitor::{EdgeVisitor, context_imports};
use super::super::actual_reference::ActualReferenceBinding;
use super::super::edge_model::ExternalUiInvocationEdge;

type KatanaSource = (String, String);
type InvocationScan = (Vec<ExternalUiInvocationEdge>, Vec<String>);
#[cfg(test)]
type KatanaSourceRead = (Vec<KatanaSource>, Vec<String>);

pub(super) fn katana_edges(binding: &ActualReferenceBinding<'_>) -> Result<InvocationScan, String> {
    let paths = binding
        .input()
        .root
        .evidence
        .katana_tree
        .iter()
        .map(|entry| entry.source_path.clone())
        .collect::<Vec<_>>();
    let mut sources = Vec::with_capacity(paths.len());
    for relative in paths {
        let bytes = binding.read_source(&binding.katana_root().join(&relative))?;
        let source = String::from_utf8(bytes).map_err(|error| {
            format!("KatanA invocation source is not UTF-8: {relative}: {error}")
        })?;
        sources.push((relative, source));
    }
    let mut unresolved = Vec::new();
    let (edges, scan_unresolved) = scan_katana_sources(&sources);
    unresolved.extend(scan_unresolved);
    Ok((edges, unresolved))
}

#[cfg(test)]
pub(super) fn read_katana_sources(root: &std::path::Path, paths: &[String]) -> KatanaSourceRead {
    let mut sources = Vec::new();
    let mut unresolved = Vec::new();
    for relative in paths {
        let path = root.join(relative);
        match fs::read_to_string(&path) {
            Ok(source) => sources.push((relative.clone(), source)),
            Err(error) => unresolved.push(format!(
                "KatanA invocation source unreadable: {relative}: {error}"
            )),
        }
    }
    (sources, unresolved)
}

pub(super) fn scan_katana_sources(sources: &[KatanaSource]) -> InvocationScan {
    let mut visitor = EdgeVisitor::default();
    let mut unresolved = Vec::new();
    for (path, source) in sources {
        let file = match syn::parse_file(source) {
            Ok(file) => file,
            Err(error) => {
                unresolved.push(format!(
                    "KatanA invocation source AST parse failure: {path}: {error}"
                ));
                continue;
            }
        };
        visitor.reset_file(path, source, context_imports(&file));
        visitor.visit_file(&file);
        unresolved.append(&mut visitor.invocation_ambiguities);
    }
    finish_invocation_scan(visitor, unresolved)
}

fn finish_invocation_scan(mut visitor: EdgeVisitor, mut unresolved: Vec<String>) -> InvocationScan {
    let found = visitor
        .edges
        .iter()
        .map(|edge| edge.dependency_symbol.as_str())
        .collect::<BTreeSet<_>>();
    for required in super::REQUIRED {
        if !found.contains(required) {
            unresolved.push(format!("missing exact KatanA invocation edge: {required}"));
        }
    }
    if visitor.dynamic || visitor.macro_ambiguity {
        unresolved.push("macro/dynamic ambiguity remains in the bounded invocation scan".into());
    }
    visitor.edges.sort_by(|a, b| {
        (
            a.source_file.as_str(),
            a.span.as_str(),
            a.dependency_symbol.as_str(),
        )
            .cmp(&(
                b.source_file.as_str(),
                b.span.as_str(),
                b.dependency_symbol.as_str(),
            ))
    });
    (visitor.edges, unresolved)
}
