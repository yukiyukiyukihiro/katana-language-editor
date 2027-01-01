use std::collections::BTreeSet;

use super::super::{
    generation,
    model::{Catalog, Occurrence},
    reference_selector::ReferenceSelector,
    rows,
};
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    edge_model::SourceClosureFile,
    fingerprint::sha256_hex,
    fixed_reference::SdkSourceRoot,
    operational_input::FIXED_KATANA_REVISION,
    root_model::ManifestRoot,
    source_anchor::{generation::CatalogGenerator, model::SourceAnchorCatalog},
    source_requirement_alias_ledger::{
        ALIAS_LEDGER, REQUIREMENTS, ROOT_MANIFEST, RequirementSourceAliasLedger, SourceRootManifest,
    },
};

#[path = "sdk_fixture_tests.rs"]
mod tests;

pub(super) const ROOT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../katana");

pub(in crate::source_closure) struct Fixture {
    pub(in crate::source_closure) sdk: SdkSourceRoot,
    pub(in crate::source_closure) closure: SourceClosureArtifact,
    pub(super) closure_bytes: Vec<u8>,
    pub(super) anchors: SourceAnchorCatalog,
    pub(super) anchor_bytes: Vec<u8>,
    pub(in crate::source_closure::requirement_reference_catalog) catalog: Catalog,
}

impl Fixture {
    pub(in crate::source_closure) fn load() -> Result<Self, String> {
        Self::load_with_paths(&[])
    }

    pub(in crate::source_closure) fn load_with_paths(extra_paths: &[&str]) -> Result<Self, String> {
        let sdk = SdkSourceRoot::open_default()?;
        let paths = authenticated_paths(extra_paths)?;
        let files = read_files(&sdk, paths)?;
        let closure = source_closure(files);
        let closure_bytes = closure.publication_bytes()?;
        let anchors =
            CatalogGenerator::catalog_for_authenticated_source(&closure, &closure_bytes, &sdk)?;
        let anchor_bytes = generation::canonical(&anchors)?;
        let catalog = generation::build(&closure, &closure_bytes, &anchor_bytes, &anchors, &sdk)?;
        Ok(Self {
            sdk,
            closure,
            closure_bytes,
            anchors,
            anchor_bytes,
            catalog,
        })
    }

    pub(super) fn validate(&self, bytes: &[u8]) -> Result<(), String> {
        super::super::validation::validate_bytes(
            bytes,
            &self.closure,
            &self.closure_bytes,
            &self.anchor_bytes,
            &self.anchors,
            &self.sdk,
        )
    }
}

fn authenticated_paths(extra_paths: &[&str]) -> Result<BTreeSet<String>, String> {
    let aliases = RequirementSourceAliasLedger::verified_alias_entries()?;
    let manifest: SourceRootManifest =
        serde_json::from_str(ROOT_MANIFEST).map_err(|error| error.to_string())?;
    let mut paths = aliases
        .iter()
        .map(|alias| alias.source_path.clone())
        .collect::<BTreeSet<_>>();
    for row in rows::collect(REQUIREMENTS)? {
        for occurrence in row.occurrences {
            include_canonical_path(&mut paths, &occurrence, &manifest);
        }
    }
    paths.extend(extra_paths.iter().map(|path| (*path).to_owned()));
    Ok(paths)
}

fn source_closure(files: Vec<SourceClosureFile>) -> SourceClosureArtifact {
    SourceClosureArtifact {
        root: root(),
        files,
        profiles: Vec::new(),
        external_ui_semantic_dependencies: Vec::new(),
        unresolved_edges: Vec::new(),
        source_derived_native_target: None,
        context_menu_target_manifest: None,
    }
}

fn include_canonical_path(
    paths: &mut BTreeSet<String>,
    occurrence: &Occurrence,
    manifest: &SourceRootManifest,
) {
    if let Some(selector) = ReferenceSelector::parse(occurrence) {
        let path = selector.path();
        /* WHY: 相対参照を SDK ルートと誤認しないよう、固定宣言の完全なパスだけを読む。 */
        let declared = manifest.file_roots.iter().any(|root| root == path)
            || manifest.directory_roots.iter().any(|root| {
                path.strip_prefix(root.as_str())
                    .is_some_and(|suffix| suffix.starts_with('/'))
            });
        if declared && !path.contains(['{', '}']) {
            paths.insert(path.into());
        }
    }
}

fn read_files(
    sdk: &SdkSourceRoot,
    paths: BTreeSet<String>,
) -> Result<Vec<SourceClosureFile>, String> {
    let mut files = Vec::new();
    for path in paths {
        files.push(SourceClosureFile {
            sha256: sha256_hex(&sdk.read(&path)?),
            path,
            incoming_edges: Vec::new(),
            classification: "diagnostic_fixture".into(),
            classification_rationale: "fixed SDK bytes; not execution evidence".into(),
        });
    }
    Ok(files)
}

fn root() -> ManifestRoot {
    ManifestRoot {
        schema_version: "1".into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        katana_tree_fingerprint: "diagnostic-fixture".into(),
        katana_external_ui_fingerprint: "diagnostic-fixture".into(),
        user_mandated_extensions_fingerprint: "diagnostic-fixture".into(),
        source_universe_fingerprint: "diagnostic-fixture".into(),
        requirement_source_aliases_fingerprint: sha256_hex(ALIAS_LEDGER.as_bytes()),
        kle_tree_fingerprint: "diagnostic-fixture".into(),
        kuc_tree_fingerprint: "diagnostic-fixture".into(),
        release_profile_matrix_fingerprint: "diagnostic-fixture".into(),
        generator_fingerprint: "diagnostic-fixture".into(),
        generated_at_utc: "diagnostic-fixture".into(),
        static_leaf_count: None,
        expected_leaf_ids: None,
    }
}
