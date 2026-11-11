use super::{admission_witness::CaptureWitnessEvidence, capture::CurrentSourceContext};
use crate::source_closure::{fingerprint::sha256_hex, operational_input::FIXED_KATANA_REVISION};
use serde::{Deserialize, Serialize};

const UNIVERSE: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/v0-1-0-katana-editor-source-universe.md"
));
const ROOTS: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/v0-1-0-source-closure-roots.json"
));
pub(super) const CORE: [&str; 4] = [
    "crates/katana-core/src/search/mod.rs",
    "crates/katana-core/src/search/types.rs",
    "crates/katana-core/src/workspace/mod.rs",
    "crates/katana-core/src/workspace/types.rs",
];

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct CoreAdmission {
    exact_path: String,
    file_sha256: String,
    fixed_revision: String,
    origin: String,
    source_universe_sha256: String,
    roots_manifest_sha256: String,
    closure_file_ordinal: usize,
    scope_file_ordinal: usize,
    root_tree_ordinal: usize,
    profile_tree_ordinals: Vec<usize>,
}

pub(super) fn build(
    current: &CurrentSourceContext<'_>,
    witness: &CaptureWitnessEvidence,
) -> Result<Vec<CoreAdmission>, String> {
    let CaptureWitnessEvidence::Captured { witness } = witness else {
        return Ok(Vec::new());
    };
    let scopes = current.scopes.validated_source_bytes(
        current.source,
        current.source_bytes,
        current.branches,
    )?;
    let mut records = Vec::new();
    for path in CORE {
        let Some(record) = core_admission(current, witness, &scopes, path)? else {
            continue;
        };
        records.push(record);
    }
    Ok(records)
}

fn core_admission(
    current: &CurrentSourceContext<'_>,
    witness: &super::admission_witness::CaptureWitness,
    scopes: &[(&str, &str, &str)],
    path: &str,
) -> Result<Option<CoreAdmission>, String> {
    let Some((closure, scope, raw)) = source_ordinals(current, witness, scopes, path)? else {
        return Ok(None);
    };
    if closure.1 != scope.1 || closure.1 != raw.1 {
        return Err(format!("canonical core admission SHA mismatch: {path}"));
    }
    let profile_tree_ordinals = profile_ordinals(witness, path, &closure.1)?;
    let root = &witness.input.root;
    if root.source_universe_fingerprint != sha256_hex(UNIVERSE) {
        return Err("canonical core source-universe differs from checker-owned bytes".into());
    }
    Ok(Some(CoreAdmission {
        exact_path: path.into(),
        file_sha256: closure.1,
        fixed_revision: FIXED_KATANA_REVISION.into(),
        origin: "fixed_katana_workspace".into(),
        source_universe_sha256: root.source_universe_fingerprint.clone(),
        roots_manifest_sha256: sha256_hex(ROOTS),
        closure_file_ordinal: closure.0,
        scope_file_ordinal: scope.0,
        root_tree_ordinal: raw.0,
        profile_tree_ordinals,
    }))
}

type SourceOrdinal = (usize, String);
type SourceOrdinals = (SourceOrdinal, SourceOrdinal, SourceOrdinal);

fn source_ordinals(
    current: &CurrentSourceContext<'_>,
    witness: &super::admission_witness::CaptureWitness,
    scopes: &[(&str, &str, &str)],
    path: &str,
) -> Result<Option<SourceOrdinals>, String> {
    let Some(closure) = closure_ordinal(current, path)? else {
        return Ok(None);
    };
    let Some(scope) = scope_ordinal(scopes, path)? else {
        return Ok(None);
    };
    let Some(raw) = root_ordinal(witness, path)? else {
        return Ok(None);
    };
    Ok(Some((closure, scope, raw)))
}

fn closure_ordinal(
    current: &CurrentSourceContext<'_>,
    path: &str,
) -> Result<Option<(usize, String)>, String> {
    optional_unique(
        current
            .source
            .files
            .iter()
            .enumerate()
            .filter(|(_, file)| file.path == path)
            .map(|(n, file)| (n, file.sha256.clone())),
    )
}

fn scope_ordinal(
    scopes: &[(&str, &str, &str)],
    path: &str,
) -> Result<Option<(usize, String)>, String> {
    optional_unique(
        scopes
            .iter()
            .enumerate()
            .filter(|(_, file)| file.0 == path)
            .map(|(n, file)| (n, file.1.to_owned())),
    )
}

fn root_ordinal(
    witness: &super::admission_witness::CaptureWitness,
    path: &str,
) -> Result<Option<(usize, String)>, String> {
    optional_unique(
        witness
            .input
            .root
            .evidence
            .katana_tree
            .iter()
            .enumerate()
            .filter(|(_, file)| file.source_path == path)
            .map(|(n, file)| (n, file.evidence.sha256.clone())),
    )
}

fn profile_ordinals(
    witness: &super::admission_witness::CaptureWitness,
    path: &str,
    closure_sha256: &str,
) -> Result<Vec<usize>, String> {
    let mut ordinals = Vec::new();
    for profile in &witness.input.profile_probes {
        let suffix = format!("profiles/{}/raw/source-tree/{path}", profile.id);
        let found = unique(
            profile
                .source_tree
                .iter()
                .enumerate()
                .filter(|(_, file)| {
                    file.path == suffix || file.path == format!("evidence/{suffix}")
                })
                .map(|(n, file)| (n, file.sha256.clone())),
        )?;
        if found.1 != closure_sha256 {
            return Err("canonical core profile admission differs".into());
        }
        ordinals.push(found.0);
    }
    Ok(ordinals)
}
fn unique<T: Eq>(mut matches: impl Iterator<Item = (usize, T)>) -> Result<(usize, T), String> {
    let one = matches
        .next()
        .ok_or("canonical core admission member missing")?;
    if matches.next().is_some() {
        return Err("canonical core admission member duplicated".into());
    }
    Ok(one)
}

fn optional_unique<T: Eq>(
    mut matches: impl Iterator<Item = (usize, T)>,
) -> Result<Option<(usize, T)>, String> {
    let one = matches.next();
    if matches.next().is_some() {
        return Err("canonical core admission member duplicated".into());
    }
    Ok(one)
}
