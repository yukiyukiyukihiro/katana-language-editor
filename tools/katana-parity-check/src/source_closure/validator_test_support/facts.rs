use crate::source_closure::model::{
    ActionOrigin, ActionOriginInput, ActionOriginsArtifact, BranchCatalogArtifact, BranchRecord,
    CANONICAL_PROFILE_IDS, ExecutionKind, ExecutionRecord, ExecutionRecordArtifact, ManifestRoot,
    TextSpan,
};

pub(super) fn action_artifact(root: ManifestRoot, leaf_id: &str) -> ActionOriginsArtifact {
    ActionOriginsArtifact {
        root,
        actions: vec![ActionOrigin {
            action_id: "AppAction::FormatBold".to_string(),
            definition_span: "src/lib.rs:10".to_string(),
            construction_sites: vec!["src/lib.rs:11".to_string()],
            origin_classification: "editor_direct_ui".to_string(),
            active_profile_ids: CANONICAL_PROFILE_IDS
                .iter()
                .map(|id| (*id).to_string())
                .collect(),
            origin_input: Some(ActionOriginInput {
                kind: "pointer".to_string(),
                source_span: "src/lib.rs:11".to_string(),
            }),
            forward_route: vec!["menu.editor.format_bold".to_string()],
            kle_leafs: vec![leaf_id.to_string()],
            fingerprint: "sha256:action".to_string(),
            predecessor_actions: None,
            state_span: None,
            no_renderer_or_shortcut_rationale: None,
        }],
        unresolved_action_origins: vec![],
    }
}

pub(super) fn branch_artifact(root: ManifestRoot, leaf_id: &str) -> BranchCatalogArtifact {
    BranchCatalogArtifact {
        root,
        branches: vec![BranchRecord {
            branch_id: "branch-format-bold".to_string(),
            file: "crates/katana-ui/src/views/panels/editor/text_edit.rs".to_string(),
            symbol: "menu::format_bold".to_string(),
            span: TextSpan {
                start_line: 10,
                end_line: 20,
            },
            kind: "if".to_string(),
            condition: "has_selection".to_string(),
            active_profile_ids: CANONICAL_PROFILE_IDS
                .iter()
                .map(|id| (*id).to_string())
                .collect(),
            inactive_profile_predicates: vec![],
            outcomes: vec![format!("leaf:{leaf_id}")],
            incoming_edges: vec![],
            source_excerpt_sha256: "sha256:excerpt".to_string(),
        }],
        unclassified_branch_ids: vec![],
    }
}

pub(super) fn execution_artifact(root: ManifestRoot, leaf_id: &str) -> ExecutionRecordArtifact {
    ExecutionRecordArtifact {
        root,
        executions: CANONICAL_PROFILE_IDS
            .iter()
            .enumerate()
            .map(|(index, profile_id)| ExecutionRecord {
                execution_kind: ExecutionKind::KatanaHost,
                execution_id: if index == 0 {
                    "exec-format-bold".to_string()
                } else {
                    format!("exec-format-bold-{profile_id}")
                },
                execution_profile_id: (*profile_id).to_string(),
                leaf_id: leaf_id.to_string(),
                action_route_signature: "AppAction::FormatBold".to_string(),
                status: "passing".to_string(),
            })
            .collect(),
        stale_or_missing_leafs: vec![],
    }
}
