use super::*;

pub(super) fn entries() -> [AliasEntry; 1] {
    [AliasEntry {
        requirement_id: "editor.one".into(),
        short_reference: "lib.rs".into(),
        source_path: "crates/katana-ui/src/editor.rs".into(),
    }]
}

pub(super) fn branches(
    facts: &fixture::FixtureFacts,
) -> Result<super::super::super::model::BranchCatalogArtifact, String> {
    materialize_branch_catalog(facts.root.clone(), &facts.state, &[], facts._fixture.path())
        .map_err(|error| error.to_string())
}

pub(super) fn reordered_report(
    facts: fixture::FixtureFacts,
    mut branches: super::super::super::model::BranchCatalogArtifact,
) -> Result<StructuredLeafCandidatesReport, String> {
    let mut entries = entries().to_vec();
    entries.reverse();
    branches.branches.reverse();
    let requirements = RequirementBindingResult::build(&entries, &facts.source, &branches)?;
    let mut state = facts.state;
    state.action_constructions.reverse();
    state.dispatch_arms.reverse();
    let actions = SourceActionBindingReport::build(&state, &facts.source, &requirements)?;
    StructuredLeafCandidatesReport::build(&facts.source, &branches, &requirements, &actions)
}

pub(super) fn assert_root_change_rejected(
    facts: &fixture::FixtureFacts,
    branches: &super::super::super::model::BranchCatalogArtifact,
    actions: &SourceActionBindingReport,
    mutate: fn(&mut super::super::super::model::ManifestRoot),
) {
    let mut changed = branches.clone();
    mutate(&mut changed.root);
    assert!(
        StructuredLeafCandidatesReport::build(
            &facts.source,
            &changed,
            &facts.requirements,
            actions
        )
        .is_err()
    );
}

pub(super) fn assert_all_root_fields(
    facts: &fixture::FixtureFacts,
    branches: &super::super::super::model::BranchCatalogArtifact,
    actions: &SourceActionBindingReport,
) {
    let rejects = |mutate| assert_root_change_rejected(facts, branches, actions, mutate);
    rejects(|root| root.schema_version = "other".into());
    rejects(|root| root.katana_revision = "other".into());
    rejects(|root| root.katana_tree_fingerprint = "other".into());
    rejects(|root| root.katana_external_ui_fingerprint = "other".into());
    rejects(|root| root.user_mandated_extensions_fingerprint = "other".into());
    rejects(|root| root.source_universe_fingerprint = "other".into());
    rejects(|root| root.requirement_source_aliases_fingerprint = "other".into());
    rejects(|root| root.kle_tree_fingerprint = "other".into());
    rejects(|root| root.kuc_tree_fingerprint = "other".into());
    rejects(|root| root.release_profile_matrix_fingerprint = "other".into());
    rejects(|root| root.generator_fingerprint = "other".into());
    rejects(|root| root.generated_at_utc = "other".into());
    rejects(|root| root.static_leaf_count = Some(1));
    rejects(|root| root.expected_leaf_ids = Some(vec!["other".into()]));
}

pub(super) fn assert_precision_overclaims_rejected() -> Result<(), String> {
    let facts = fixture::actual_fixture().map_err(|error| error.to_string())?;
    let branches = branches(&facts)?;
    for change_route in [false, true] {
        let mut actions =
            SourceActionBindingReport::build(&facts.state, &facts.source, &facts.requirements)?;
        if change_route {
            actions.candidates[0].branch_span_precision = "exact".into();
        } else {
            actions.branch_span_precision = "exact".into();
        }
        actions.fingerprint = actions.fingerprint_value()?;
        let result = StructuredLeafCandidatesReport::build(
            &facts.source,
            &branches,
            &facts.requirements,
            &actions,
        );
        assert!(matches!(result, Err(error) if error.contains("span precision is invalid")));
    }
    Ok(())
}
