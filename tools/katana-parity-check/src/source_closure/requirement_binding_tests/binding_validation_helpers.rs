use super::super::super::artifact_model::{
    BranchRecord, InactiveProfilePredicate, SourceClosureArtifact,
};
use super::super::super::model::TextSpan;
use super::super::super::requirement_binding::RequirementBindingResult;
use super::support::{RootMutation, branch, entry};

pub(super) fn verify_bound_unbound_branch_contract() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_root = super::support::root("revision");
    let source = super::support::source(
        &manifest_root,
        &[("crates/katana-ui/src/editor.rs", "sha256:file")],
    );
    let mut catalog = branch(
        &manifest_root,
        "crates/katana-ui/src/editor.rs",
        "branch:one",
    );
    catalog.branches.push(unbound_branch_record());
    let result = RequirementBindingResult::build(
        &[entry("editor.one", "crates/katana-ui/src/editor.rs")],
        &source,
        &catalog,
    )?;
    assert_binding_result(&result, &manifest_root)?;
    let _: RequirementBindingResult = result;
    Ok(())
}

fn unbound_branch_record() -> BranchRecord {
    const UNBOUND_BRANCH_LINE: usize = 4;
    BranchRecord {
        branch_id: "branch:unbound".into(),
        file: "crates/katana-ui/src/other.rs".into(),
        symbol: "other".into(),
        span: TextSpan {
            start_line: UNBOUND_BRANCH_LINE,
            end_line: UNBOUND_BRANCH_LINE,
        },
        kind: "match".into(),
        condition: "Some(_)".into(),
        active_profile_ids: vec!["macos".into(), "linux".into()],
        inactive_profile_predicates: vec![InactiveProfilePredicate {
            profile_id: "windows".into(),
            predicate: "target_os = windows".into(),
        }],
        outcomes: Vec::new(),
        incoming_edges: vec!["edge:incoming".into()],
        source_excerpt_sha256: "sha256:other".into(),
    }
}

pub(super) fn assert_binding_result(
    result: &RequirementBindingResult,
    manifest_root: &super::super::super::root_model::ManifestRoot,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(result.bindings.len(), 1);
    assert_eq!(result.bindings[0].source_sha256, "sha256:file");
    assert_eq!(result.bindings[0].span_start_line, 2);
    assert_eq!(result.bindings[0].source_excerpt_sha256, "sha256:excerpt");
    assert_unbound_branch_details(result)?;
    assert_eq!(
        serde_json::to_value(&result.root)?,
        serde_json::to_value(manifest_root)?
    );
    Ok(())
}

fn assert_unbound_branch_details(
    result: &RequirementBindingResult,
) -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(result.unbound_branches.len(), 1);
    let branch = &result.unbound_branches[0];
    assert_eq!(branch.branch_id, "branch:unbound");
    assert_eq!(branch.symbol, "other");
    assert_eq!(branch.kind, "match");
    assert_eq!(branch.condition, "Some(_)");
    assert_eq!(branch.active_profile_ids, ["macos", "linux"]);
    assert_eq!(
        serde_json::to_value(&branch.inactive_profile_predicates)?,
        serde_json::json!([{"profile_id": "windows", "predicate": "target_os = windows"}])
    );
    assert_eq!(branch.incoming_edges, ["edge:incoming"]);
    Ok(())
}

pub(super) fn assert_unresolved_sources(result: &RequirementBindingResult) {
    assert!(result.bindings.is_empty());
    assert_eq!(result.unresolved.len(), 3);
    assert!(
        result
            .unresolved
            .iter()
            .any(|item| item.reason == "source file not found")
    );
    assert!(
        result
            .unresolved
            .iter()
            .any(|item| item.reason.contains("duplicated"))
    );
    assert!(
        result
            .unresolved
            .iter()
            .any(|item| item.reason == "no branch found in source file")
    );
    assert_eq!(result.unbound_branches.len(), 1);
}

pub(super) fn assert_every_root_field(
    manifest_root: &super::super::super::root_model::ManifestRoot,
    source_artifact: &SourceClosureArtifact,
) {
    for (field, mutate) in ROOT_MUTATIONS {
        assert_root_mutation(field, mutate, manifest_root, source_artifact);
    }
}

const ROOT_MUTATIONS: [RootMutation; 14] = [
    ("schema_version", |value| {
        value.schema_version.push_str("-other")
    }),
    ("katana_revision", |value| {
        value.katana_revision.push_str("-other")
    }),
    ("katana_tree_fingerprint", |value| {
        value.katana_tree_fingerprint.push_str("-other")
    }),
    ("katana_external_ui_fingerprint", |value| {
        value.katana_external_ui_fingerprint.push_str("-other")
    }),
    ("user_mandated_extensions_fingerprint", |value| {
        value
            .user_mandated_extensions_fingerprint
            .push_str("-other")
    }),
    ("source_universe_fingerprint", |value| {
        value.source_universe_fingerprint.push_str("-other")
    }),
    ("requirement_source_aliases_fingerprint", |value| {
        value
            .requirement_source_aliases_fingerprint
            .push_str("-other")
    }),
    ("kle_tree_fingerprint", |value| {
        value.kle_tree_fingerprint.push_str("-other")
    }),
    ("kuc_tree_fingerprint", |value| {
        value.kuc_tree_fingerprint.push_str("-other")
    }),
    ("release_profile_matrix_fingerprint", |value| {
        value.release_profile_matrix_fingerprint.push_str("-other")
    }),
    ("generator_fingerprint", |value| {
        value.generator_fingerprint.push_str("-other")
    }),
    ("generated_at_utc", |value| {
        value.generated_at_utc.push_str("-other")
    }),
    ("static_leaf_count", |value| {
        value.static_leaf_count = Some(1)
    }),
    ("expected_leaf_ids", |value| {
        value.expected_leaf_ids = Some(vec!["leaf".into()])
    }),
];

fn assert_root_mutation(
    field: &str,
    mutate: fn(&mut super::super::super::root_model::ManifestRoot),
    manifest_root: &super::super::super::root_model::ManifestRoot,
    source_artifact: &SourceClosureArtifact,
) {
    let mut root = manifest_root.clone();
    mutate(&mut root);
    let catalog = branch(&root, "crates/katana-ui/src/editor.rs", "branch:one");
    assert!(
        matches!(
            RequirementBindingResult::build(
                &[entry("editor.one", "crates/katana-ui/src/editor.rs")],
                source_artifact,
                &catalog,
            ),
            Err(error) if error.contains("roots differ")
        ),
        "root field {field} was not checked"
    );
}
