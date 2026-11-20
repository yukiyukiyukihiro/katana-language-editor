#![cfg(test)]

use super::evidence;
use crate::source_closure::{
    artifact_model::SourceClosureArtifact,
    fixed_reference::SdkSourceRoot,
    operational_input::{EvidenceRef, KatanaTreeEvidence, SourceClosureInput},
    requirement_diagnostic,
};
use std::{collections::BTreeSet, path::Path};

pub(super) fn complete(
    input_path: &Path,
    sdk_root: &Path,
    source: &SourceClosureArtifact,
) -> Result<(), String> {
    let mut input: SourceClosureInput =
        serde_json::from_slice(&std::fs::read(input_path).map_err(|error| error.to_string())?)
            .map_err(|error| error.to_string())?;
    let directory = input_path.parent().ok_or("fixture input parent missing")?;
    let sdk = SdkSourceRoot::open(sdk_root)?;
    let paths = source_paths(&sdk, source)?;
    input.root.evidence.katana_tree.clear();
    for profile in &mut input.profile_probes {
        profile.source_tree.clear();
    }
    /* WHY: 元の部分unit fixtureへ本物SDKの全UI/closure bytesを補い、witnessを捏造しない。 */
    for path in paths {
        capture_file(&mut input, directory, &sdk, &path)?;
    }
    evidence::source_universe(&mut input, directory)?;
    input.katana_seed_paths = requirement_diagnostic::reference_seed_paths(sdk_root)?;
    input.katana_seed_paths.sort();
    refresh(&mut input);
    std::fs::write(input_path, input.canonical_json_bytes()?).map_err(|error| error.to_string())
}

fn source_paths(
    sdk: &SdkSourceRoot,
    source: &SourceClosureArtifact,
) -> Result<BTreeSet<String>, String> {
    let mut paths = sdk
        .directory_tree_paths("crates/katana-ui/src")?
        .into_iter()
        .filter(|path| path.ends_with(".rs"))
        .collect::<BTreeSet<_>>();
    paths.extend(source.files.iter().map(|file| file.path.clone()));
    Ok(paths)
}

fn capture_file(
    input: &mut SourceClosureInput,
    directory: &Path,
    sdk: &SdkSourceRoot,
    path: &str,
) -> Result<(), String> {
    let bytes = sdk.read(path)?;
    let root = evidence::write(
        directory,
        &format!("raw/provenance/katana-tree/{path}"),
        &bytes,
        "read-only-local-source",
        "fixture-capture",
    )?;
    input.root.evidence.katana_tree.push(KatanaTreeEvidence {
        source_path: path.into(),
        evidence: root,
    });
    for profile in &mut input.profile_probes {
        profile.source_tree.push(evidence::write(
            directory,
            &format!("profiles/{}/raw/source-tree/{path}", profile.id),
            &bytes,
            &profile.id,
            "source tree capture",
        )?);
    }
    Ok(())
}

fn refresh(input: &mut SourceClosureInput) {
    input.root.katana_tree_fingerprint =
        KatanaTreeEvidence::set_fingerprint(&input.root.evidence.katana_tree);
    for profile in &mut input.profile_probes {
        profile.source_tree_fingerprint =
            EvidenceRef::profile_tree_fingerprint(&profile.id, &profile.source_tree);
        profile.fingerprint = profile.identity_fingerprint();
    }
    input.root.release_profile_matrix_fingerprint = input.matrix_fingerprint();
}
