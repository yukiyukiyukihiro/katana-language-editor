use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::Path;

use super::checkout::{read_and_verify, verify_checkout, verify_fixed_blob};
use super::inputs::DiagnosticInputs;
use super::root::diagnostic_root;
use super::source_scan::scan_source;
use crate::source_closure::{
    branch_catalog::ValidatedScopeSourceBytes,
    external_ui_dependency::audit_locked_sources,
    fingerprint::sha256_hex,
    model::{ExternalUiDependency, ManifestRoot, SourceClosureArtifact, SourceClosureFile},
    qualified_action_binding,
    scan_state::ScanState,
};

pub(super) struct DiagnosticCapture {
    pub(super) state: ScanState,
    pub(super) source: SourceClosureArtifact,
    pub(super) requirements: Vec<u8>,
    invocation_sources: InvocationSources,
    lock_bytes: Vec<u8>,
}

pub(super) fn capture_source(
    katana_root: &Path,
    checked: DiagnosticInputs,
) -> Result<DiagnosticCapture, String> {
    let (state, invocation_sources) = scan(katana_root, checked.paths)?;
    let lock_bytes = read_and_verify(katana_root, "Cargo.lock")?;
    let external_ui = audit_locked_sources(katana_root, &lock_bytes, &invocation_sources);
    let root = diagnostic_root(
        &state,
        &checked.universe_sha,
        &checked.aliases_sha,
        &external_ui.fingerprint,
    )?;
    let source = make_source(&state, root, external_ui);
    Ok(DiagnosticCapture {
        state,
        source,
        requirements: checked.requirements,
        invocation_sources,
        lock_bytes,
    })
}

type InvocationSources = Vec<(String, String)>;

fn scan(katana_root: &Path, paths: Vec<String>) -> Result<(ScanState, InvocationSources), String> {
    let mut state = ScanState::default();
    let mut queue = paths
        .into_iter()
        .map(|path| katana_root.join(path))
        .collect::<VecDeque<_>>();
    let mut seen = BTreeSet::new();
    let mut invocation_sources = Vec::new();
    while let Some(path) = queue.pop_front() {
        if let Some(source) = scan_source(katana_root, &path, &mut state, &mut queue, &mut seen)? {
            invocation_sources.push(source);
        }
    }
    state.finalize_unscanned_targets();
    qualified_action_binding::resolve(&mut state, |path| read_and_verify(katana_root, path))?;
    Ok((state, invocation_sources))
}

fn make_source(
    state: &ScanState,
    root: ManifestRoot,
    external_ui: ExternalUiDependency,
) -> SourceClosureArtifact {
    let edge_index = state
        .edges
        .iter()
        .map(|edge| (edge.id.clone(), edge.clone()))
        .collect::<BTreeMap<_, _>>();
    let files = state
        .files
        .iter()
        .map(|(path, file)| SourceClosureFile {
            path: path.clone(),
            sha256: file.sha256.clone(),
            incoming_edges: file
                .incoming_edges
                .iter()
                .filter_map(|id| edge_index.get(id).cloned())
                .collect(),
            classification: file.classification.clone(),
            classification_rationale: file.classification_rationale.clone(),
        })
        .collect();
    SourceClosureArtifact {
        root,
        profiles: Vec::new(),
        files,
        external_ui_semantic_dependencies: vec![external_ui],
        unresolved_edges: state.unresolved_edges.clone(),
        source_derived_native_target: None,
        context_menu_target_manifest: None,
    }
}

impl DiagnosticCapture {
    pub(super) fn authenticated_sources(
        &self,
    ) -> Result<Vec<ValidatedScopeSourceBytes<'_>>, String> {
        self.invocation_sources
            .iter()
            .map(|(path, text)| {
                let file = self
                    .state
                    .files
                    .get(path)
                    .ok_or_else(|| format!("captured source is missing from scan: {path}"))?;
                Ok((path.as_str(), file.sha256.as_str(), text.as_str()))
            })
            .collect()
    }

    pub(super) fn verify_unchanged(&self, katana_root: &Path) -> Result<(), String> {
        for (path, file) in &self.state.files {
            verify_fixed_blob(katana_root, path, Some(&file.sha256))?;
        }
        verify_fixed_blob(
            katana_root,
            "Cargo.lock",
            Some(&sha256_hex(&self.lock_bytes)),
        )?;
        verify_checkout(katana_root)
    }
}
