use super::*;

#[test]
fn ungroup_binding_reads_the_fixed_drop_branch_and_reorder_path() -> Result<(), String> {
    let (case, anchors) = binding_route(ReorderCase::Ungroup);
    let [branch, decision, dispatch, same_slot, removal] = anchors else {
        return Err(
            "ungroup must bind the drop branch, decision, dispatch and removal path".into(),
        );
    };
    assert_eq!(case, "tab-drag-same-position-ungroup");
    assert_eq!((branch.start_line, branch.end_line), (90, 94));
    assert_eq!(branch.marker, "Some(None) => {");
    assert_eq!((decision.start_line, decision.end_line), (95, 101));
    assert_eq!(decision.marker, "to: src,");
    assert_eq!(dispatch.path, DISPATCH.path);
    assert_eq!(same_slot.path, HANDLER);
    assert_eq!(removal.marker, "g.members.retain(|m| m != &doc_str);");
    let sdk = SdkSourceRoot::open_default()?;
    for anchor in anchors {
        anchor.read(&sdk)?;
    }
    Ok(())
}

#[test]
fn transfer_binding_rejects_ungroup_case_and_decision_span() -> Result<(), String> {
    let mut binding = FunctionalSourceBinding {
        schema: SCHEMA.into(),
        case: UNGROUP_CASE.into(),
        katana_revision: FIXED_KATANA_REVISION.into(),
        source: vec![super::super::SourceAnchor {
            path: DECISION.into(),
            start_line: SAME_SLOT_UNGROUP_START,
            end_line: 101,
            source_sha256: "sha256:file".into(),
            excerpt_sha256: "sha256:excerpt".into(),
        }],
        artifacts: Default::default(),
    };
    let matches = |binding: &FunctionalSourceBinding, start, end| {
        let bytes = serde_json::to_vec(binding).map_err(|error| error.to_string())?;
        matches_tab_reorder_binding(&bytes, (DECISION, start, end, "sha256:file"))
    };
    assert!(!matches(&binding, 95, 101)?);
    binding.case = TRANSFER_CASE.into();
    assert!(!matches(&binding, 95, 101)?);
    binding.source[0].start_line = TRANSFER_DECISION.start_line;
    binding.source[0].end_line = TRANSFER_DECISION.end_line;
    assert!(matches(&binding, 80, 86)?);
    binding.case = UNGROUP_CASE.into();
    assert!(!matches(&binding, 80, 86)?);
    Ok(())
}
