use crate::source_closure::model::{ManifestRoot, ProfileRecord};

pub(super) fn sample_root() -> ManifestRoot {
    ManifestRoot {
        schema_version: "1".to_string(),
        katana_revision: "rev".to_string(),
        katana_tree_fingerprint: "katana-tree".to_string(),
        katana_external_ui_fingerprint: "external-ui".to_string(),
        user_mandated_extensions_fingerprint: "user-ext".to_string(),
        source_universe_fingerprint: "source-universe".to_string(),
        requirement_source_aliases_fingerprint: "aliases".to_string(),
        kle_tree_fingerprint: "kle-tree".to_string(),
        kuc_tree_fingerprint: "kuc-tree".to_string(),
        release_profile_matrix_fingerprint: "matrix".to_string(),
        generator_fingerprint: "generator".to_string(),
        generated_at_utc: "1970-01-01T00:00:00Z".to_string(),
        static_leaf_count: None,
        expected_leaf_ids: None,
    }
}

pub(super) fn sample_profile(id: &str) -> ProfileRecord {
    ProfileRecord {
        id: id.to_string(),
        runner_label: id.to_string(),
        katana_revision: crate::source_closure::operational_input::FIXED_KATANA_REVISION
            .to_string(),
        fingerprint: format!("{id}-fp"),
        rustc_host_triple: "x86_64-unknown-linux-gnu".to_string(),
        rustc_cfg_sha256: format!("{id}-cfg"),
        cargo_resolution_sha256: format!("{id}-metadata"),
        lockfile_sha256: format!("{id}-lock"),
        active_edge_ids: vec![],
        inactive_cfg_edges: vec![],
    }
}
