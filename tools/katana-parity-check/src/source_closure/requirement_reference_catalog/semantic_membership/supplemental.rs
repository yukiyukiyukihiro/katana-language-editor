use serde::{Deserialize, Serialize};

use crate::source_closure::{
    artifact_model::SourceClosureArtifact, fingerprint::sha256_hex, fixed_reference::SdkSourceRoot,
};

const PATHS: [&str; 4] = [
    "crates/katana-core/src/search/mod.rs",
    "crates/katana-core/src/search/types.rs",
    "crates/katana-core/src/workspace/mod.rs",
    "crates/katana-core/src/workspace/types.rs",
];

#[derive(Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Observation {
    path: String,
    sha256: String,
    origin: Origin,
    canonical_admission: Admission,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Origin {
    FixedKatanaWorkspaceOutsideClosure,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Admission {
    Open,
}

pub(super) fn reject_admission(closure: &SourceClosureArtifact) -> Result<(), String> {
    if closure
        .files
        .iter()
        .any(|file| PATHS.contains(&file.path.as_str()))
    {
        return Err("four supplemental core files require separate canonical admission; StageA cannot admit them".into());
    }
    Ok(())
}

pub(super) fn observe(sdk: &SdkSourceRoot) -> Result<Vec<Observation>, String> {
    PATHS
        .iter()
        .map(|path| {
            Ok(Observation {
                path: (*path).into(),
                sha256: sha256_hex(&sdk.read(path)?),
                origin: Origin::FixedKatanaWorkspaceOutsideClosure,
                canonical_admission: Admission::Open,
            })
        })
        .collect()
}
