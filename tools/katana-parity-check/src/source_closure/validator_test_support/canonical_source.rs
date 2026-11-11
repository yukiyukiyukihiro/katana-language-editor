use std::{collections::BTreeSet, path::Path};

use crate::source_closure::{
    artifact_model::SourceClosureArtifact, edge_model::SourceClosureFile, fingerprint,
    operational_process, source_anchor_binding::SourceAnchorEvidence,
    source_requirement_alias_ledger::RequirementSourceAliasLedger,
};

pub(super) fn capture(
    source: &mut SourceClosureArtifact,
    katana_root: &Path,
) -> Result<(Vec<u8>, SourceAnchorEvidence), String> {
    let mut captured_paths = BTreeSet::new();
    for alias in RequirementSourceAliasLedger::verified_alias_entries()? {
        if !captured_paths.insert(alias.source_path.clone()) {
            continue;
        }
        let spec = format!("{}:{}", source.root.katana_revision, alias.source_path);
        let bytes = operational_process::git_output(katana_root, &["show", &spec])?;
        let source_hash = fingerprint::sha256_hex(&bytes);
        if let Some(file) = source
            .files
            .iter_mut()
            .find(|file| file.path == alias.source_path)
        {
            file.sha256 = source_hash;
        } else {
            source.files.push(SourceClosureFile {
                path: alias.source_path,
                sha256: source_hash,
                incoming_edges: vec![],
                classification: "captured_fixture".into(),
                classification_rationale: "fixed Git alias source for canonical admission fixture"
                    .into(),
            });
        }
    }
    let source_bytes = source.publication_bytes()?;
    let evidence = SourceAnchorEvidence::capture(source, &source_bytes, katana_root)?;
    Ok((source_bytes, evidence))
}
