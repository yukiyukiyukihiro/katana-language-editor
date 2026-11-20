pub(super) fn assert_routes(
    value: &serde_json::Value,
    analysis: &super::RequirementAnalysis,
    captured: &crate::source_closure::requirement_diagnostic::analysis::DiagnosticCapture,
    branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) -> Result<(), String> {
    let population = &value["population"];
    let raw = assert_population_shape(population)?;
    assert_raw_route_records(raw, &analysis.source_action_bindings.fingerprint)?;
    assert_scanner_population(population, analysis)?;
    assert_explicit_raw_routes(raw);
    assert_eq!(value["raw_t3_route"]["registration_id"], "file.save");
    assert_candidate_population(analysis, captured, branches)
}

fn assert_population_shape(
    population: &serde_json::Value,
) -> Result<&Vec<serde_json::Value>, String> {
    assert_eq!(
        population["file_registrations"].as_array().map(Vec::len),
        Some(FILE_REGISTRATION_COUNT)
    );
    let raw = population["raw_zero_reference_routes"]
        .as_array()
        .ok_or("missing zero T3 routes")?;
    let ids = raw
        .iter()
        .filter_map(|route| route["registration_id"].as_str())
        .collect::<std::collections::BTreeSet<_>>();
    assert_eq!(raw.len(), RAW_ROUTE_COUNT);
    assert_eq!(ids, std::collections::BTreeSet::from(RAW_REGISTRATION_IDS));
    Ok(raw)
}

fn assert_scanner_population(
    population: &serde_json::Value,
    analysis: &super::RequirementAnalysis,
) -> Result<(), String> {
    let (scanner_file, scanner_raw, scanner_hash) =
        crate::source_closure::static_command::diagnostic_scanner_population(
            crate::source_closure::fixed_reference::fixed_reference_root()?,
            &analysis.source_action_bindings,
        )?;
    assert_eq!(population["file_registrations"], scanner_file);
    assert_eq!(population["raw_zero_reference_routes"], scanner_raw);
    assert_eq!(population["raw_zero_reference_set_sha256"], scanner_hash);
    Ok(())
}

fn assert_explicit_raw_routes(raw: &[serde_json::Value]) {
    let actual = raw
        .iter()
        .map(|route| {
            (
                route["registration_id"].as_str().unwrap_or_default(),
                route["route"]["action_variant"]
                    .as_str()
                    .unwrap_or_default(),
                route["route"]["construction"]["path"]
                    .as_str()
                    .unwrap_or_default(),
                route["route"]["dispatch"]["path"]
                    .as_str()
                    .unwrap_or_default(),
                route["route"]["dispatch_variant_pattern"]["path"]
                    .as_str()
                    .unwrap_or_default(),
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(actual, EXPECTED_RAW_ROUTES);
}

fn assert_candidate_population(
    analysis: &super::RequirementAnalysis,
    captured: &crate::source_closure::requirement_diagnostic::analysis::DiagnosticCapture,
    branches: &crate::source_closure::artifact_model::BranchCatalogArtifact,
) -> Result<(), String> {
    assert_eq!(
        analysis.source_leaf_candidates.candidates.len(),
        SOURCE_CANDIDATE_COUNT
    );
    let rebuilt =
        crate::source_closure::structured_leaf_candidates::StructuredLeafCandidatesReport::build(
            &captured.source,
            branches,
            &analysis.all_bindings,
            &analysis.source_action_bindings,
        )
        .map_err(|error| error.to_string())?;
    assert_eq!(rebuilt.candidates.len(), SOURCE_CANDIDATE_COUNT);
    assert_eq!(
        rebuilt
            .candidates
            .iter()
            .map(|candidate| candidate.identity_fingerprint.as_str())
            .collect::<std::collections::BTreeSet<_>>(),
        analysis
            .source_leaf_candidates
            .candidates
            .iter()
            .map(|candidate| candidate.identity_fingerprint.as_str())
            .collect::<std::collections::BTreeSet<_>>()
    );
    Ok(())
}

pub(super) fn assert_raw_route_records(
    raw: &[serde_json::Value],
    parent: &str,
) -> Result<(), String> {
    for joined in raw {
        assert_eq!(joined["parent_fingerprint"], parent);
        let route: crate::source_closure::source_action_binding::SourceActionRouteCandidate =
            serde_json::from_value(joined["route"].clone()).map_err(|error| error.to_string())?;
        assert_eq!(
            joined["route_identity"],
            crate::source_closure::structured_leaf_candidates::route_identity(&route)?
        );
        assert!(route.requirement_binding_ids.is_empty());
    }
    Ok(())
}

const FILE_REGISTRATION_COUNT: usize = 6;
const RAW_ROUTE_COUNT: usize = 4;
const SOURCE_CANDIDATE_COUNT: usize = 182;
const RAW_REGISTRATION_IDS: [&str; RAW_ROUTE_COUNT] = [
    "file.open_file_current_workspace",
    "file.close_workspace",
    "file.save",
    "file.restore_closed",
];
type ExpectedRawRoute = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
);

const EXPECTED_RAW_ROUTES: [ExpectedRawRoute; 4] = [
    (
        "file.open_file_current_workspace",
        "PickOpenFileInCurrentWorkspace",
        "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        "crates/katana-ui/src/app/action/dispatch_secondary.rs",
        "crates/katana-ui/src/app/action/dispatch_secondary.rs",
    ),
    (
        "file.close_workspace",
        "CloseWorkspace",
        "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        "crates/katana-ui/src/app/action/dispatch.rs",
        "crates/katana-ui/src/app/action/dispatch.rs",
    ),
    (
        "file.save",
        "SaveDocument",
        "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        "crates/katana-ui/src/app/action/dispatch.rs",
        "crates/katana-ui/src/app/action/dispatch.rs",
    ),
    (
        "file.restore_closed",
        "RestoreClosedDocument",
        "crates/katana-ui/src/state/command_inventory/file_commands.rs",
        "crates/katana-ui/src/app/action/dispatch_secondary.rs",
        "crates/katana-ui/src/app/action/dispatch_secondary.rs",
    ),
];
