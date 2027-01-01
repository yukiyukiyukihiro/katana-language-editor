use std::collections::BTreeSet;

use crate::source_closure::{
    branch_catalog::source::ParsedSpan,
    edge_model::ClosureEdge,
    fingerprint::sha256_hex,
    operational_cfg_predicate::eval_cfg,
    operational_input::{FIXED_KATANA_REVISION, InactiveCfgEdge},
    profile_model::ProfileRecord,
    root_model::{CANONICAL_PROFILE_IDS, ManifestRoot},
};

pub(super) fn profiles(edges: &[ClosureEdge]) -> Result<Vec<ProfileRecord>, String> {
    CANONICAL_PROFILE_IDS
        .into_iter()
        .map(|id| {
            let values = match id {
                "macos-latest" => ["unix", "target_os=\"macos\""],
                "windows-latest" => ["windows", "target_os=\"windows\""],
                "ubuntu-latest" => ["unix", "target_os=\"linux\""],
                _ => return Err(format!("unknown fixture profile: {id}")),
            }
            .into_iter()
            .map(str::to_string)
            .collect::<BTreeSet<_>>();
            Ok(ProfileRecord {
                id: id.into(),
                runner_label: id.into(),
                katana_revision: FIXED_KATANA_REVISION.into(),
                fingerprint: "synthetic-canonical-authority".into(),
                rustc_host_triple: "synthetic-not-native".into(),
                rustc_cfg_sha256: "synthetic-cfg".into(),
                cargo_resolution_sha256: "synthetic-resolution".into(),
                lockfile_sha256: "synthetic-lock".into(),
                active_edge_ids: Vec::new(),
                inactive_cfg_edges: synthetic_inactive_cfg_edges(edges, &values)?,
            })
        })
        .collect()
}

fn synthetic_inactive_cfg_edges(
    edges: &[ClosureEdge],
    values: &BTreeSet<String>,
) -> Result<Vec<InactiveCfgEdge>, String> {
    let mut inactive = Vec::new();
    for edge in edges.iter().filter(|edge| edge.kind == "cfg") {
        let predicate = edge
            .to_symbol
            .as_deref()
            .ok_or("fixture cfg predicate absent")?;
        if eval_cfg(predicate, values)? {
            continue;
        }
        let position = ParsedSpan::parse(&edge.span)?;
        let span = format!(
            "{}:{}:{}",
            edge.from_file, position.start_line, position.end_line
        );
        let facts = format!("{}\0{}\0{}", edge.from_file, span, predicate);
        inactive.push(InactiveCfgEdge {
            edge_id: format!("cfg:{}", sha256_hex(facts.as_bytes())),
            predicate: predicate.into(),
            span,
        });
    }
    Ok(inactive)
}

pub(super) fn synthetic_root() -> ManifestRoot {
    ManifestRoot {
        schema_version: "source-closure.v1".into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        katana_tree_fingerprint: "synthetic-tree".into(),
        katana_external_ui_fingerprint: "synthetic-external".into(),
        user_mandated_extensions_fingerprint: "synthetic-extensions".into(),
        source_universe_fingerprint: "synthetic-universe".into(),
        requirement_source_aliases_fingerprint: "synthetic-aliases".into(),
        kle_tree_fingerprint: "synthetic-kle".into(),
        kuc_tree_fingerprint: "synthetic-kuc".into(),
        release_profile_matrix_fingerprint: "synthetic-profiles".into(),
        generator_fingerprint: "synthetic-generator".into(),
        generated_at_utc: "2026-10-20T00:00:00Z".into(),
        static_leaf_count: None,
        expected_leaf_ids: None,
    }
}
