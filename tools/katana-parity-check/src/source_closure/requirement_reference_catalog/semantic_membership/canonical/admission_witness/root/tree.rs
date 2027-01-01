use std::collections::BTreeMap;

use super::EvidenceCheck;
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    fingerprint::sha256_hex,
    fixed_reference::SdkSourceRoot,
    operational_evidence::validate_rust_source_path,
    operational_input::{KatanaTreeEvidence, SourceClosureInput},
};

pub(super) fn validate_katana_tree<'a>(
    input: &'a SourceClosureInput,
    sdk: Option<&SdkSourceRoot>,
    check: &mut EvidenceCheck,
) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let root = &input.root;
    let tree = &root.evidence.katana_tree;
    validate_katana_tree_order(root, tree)?;
    collect_katana_tree_files(tree, sdk, check)
}

fn validate_katana_tree_order(
    root: &crate::source_closure::operational_input::RootProvenance,
    tree: &[KatanaTreeEvidence],
) -> Result<(), String> {
    if tree.is_empty()
        || !tree
            .windows(2)
            .all(|pair| pair[0].source_path < pair[1].source_path)
        || KatanaTreeEvidence::set_fingerprint(tree) != root.katana_tree_fingerprint
    {
        return Err("capture witness root tree order or fingerprint mismatch".into());
    }
    Ok(())
}

fn collect_katana_tree_files<'a>(
    tree: &'a [KatanaTreeEvidence],
    sdk: Option<&SdkSourceRoot>,
    check: &mut EvidenceCheck,
) -> Result<BTreeMap<&'a str, &'a str>, String> {
    let mut root_files = BTreeMap::new();
    for file in tree {
        validate_root_file(file, sdk, check)?;
        root_files.insert(file.source_path.as_str(), file.evidence.sha256.as_str());
    }
    Ok(root_files)
}

fn validate_root_file(
    file: &KatanaTreeEvidence,
    sdk: Option<&SdkSourceRoot>,
    check: &mut EvidenceCheck,
) -> Result<(), String> {
    validate_rust_source_path(&file.source_path)?;
    check.record(&file.evidence, "read-only-local-source")?;
    if let Some(sdk) = sdk
        && sha256_hex(&sdk.read(&file.source_path)?) != file.evidence.sha256
    {
        return Err(format!(
            "capture witness SDK root source differs: {}",
            file.source_path
        ));
    }
    Ok(())
}

pub(super) fn validate_closure_files<'a>(
    source: &SourceClosureArtifact,
    root_files: &BTreeMap<&'a str, &'a str>,
) -> Result<(), String> {
    for file in &source.files {
        if root_files.get(file.path.as_str()).copied() != Some(file.sha256.as_str()) {
            return Err(format!(
                "capture witness closure source missing or mismatched: {}",
                file.path
            ));
        }
    }
    Ok(())
}
