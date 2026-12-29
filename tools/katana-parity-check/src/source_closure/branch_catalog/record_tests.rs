use super::*;

#[test]
fn excludes_profiles_with_a_captured_inactive_cfg_edge() -> Result<(), String> {
    let edge = inactive_cfg_fixture_edge();
    let span = ParsedSpan::parse(&edge.span)?;
    let predicate = edge
        .to_symbol
        .as_deref()
        .ok_or_else(|| "fixture cfg predicate missing".to_string())?;
    let cfg_id = captured_cfg_id(&edge, &span, predicate);
    let profiles = profiles_with_captured_inactive_cfg_edge(&edge, &cfg_id);
    let inactive = inactive_profile_predicates(&edge, &span, &profiles);

    assert_eq!(
        active_profile_ids(&profiles, &inactive),
        ["macos-latest", "ubuntu-latest"]
    );
    Ok(())
}

fn inactive_cfg_fixture_edge() -> ClosureEdge {
    ClosureEdge {
        id: "edge:cfg".to_string(),
        from_file: "src/lib.rs".to_string(),
        kind: "cfg".to_string(),
        from_symbol: "gated".to_string(),
        to_path: None,
        to_symbol: Some("target_os = windows".to_string()),
        lexical_resolution: None,
        span: "katana:src/lib.rs:1:0-1:1".to_string(),
    }
}

fn captured_cfg_id(edge: &ClosureEdge, span: &ParsedSpan, predicate: &str) -> String {
    format!(
        "cfg:{}",
        sha256_hex(
            format!(
                "{}\0{}:{}:{}\0{}",
                edge.from_file, edge.from_file, span.start_line, span.end_line, predicate,
            )
            .as_bytes(),
        )
    )
}

fn profiles_with_captured_inactive_cfg_edge(
    edge: &ClosureEdge,
    cfg_id: &str,
) -> Vec<ProfileRecord> {
    ["macos-latest", "windows-latest", "ubuntu-latest"]
        .into_iter()
        .map(|id| ProfileRecord {
            id: id.to_string(),
            runner_label: id.to_string(),
            katana_revision: "revision".to_string(),
            fingerprint: "fingerprint".to_string(),
            rustc_host_triple: "host".to_string(),
            rustc_cfg_sha256: "cfg".to_string(),
            cargo_resolution_sha256: "resolution".to_string(),
            lockfile_sha256: "lock".to_string(),
            active_edge_ids: vec![],
            inactive_cfg_edges: (id == "windows-latest")
                .then(|| super::super::super::operational_input::InactiveCfgEdge {
                    edge_id: cfg_id.to_string(),
                    predicate: "target_os = windows".to_string(),
                    span: edge.span.clone(),
                })
                .into_iter()
                .collect(),
        })
        .collect()
}
