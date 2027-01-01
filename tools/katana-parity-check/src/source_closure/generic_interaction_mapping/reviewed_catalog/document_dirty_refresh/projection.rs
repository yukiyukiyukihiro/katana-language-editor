use super::super::super::{
    DeclaredEffectKind, GenericInteractionMappingEntry, reviewed_search::semantic_evidence,
    reviewed_text_edit::STAGED_SHOW_DECLARATION, validation,
};
use super::Selected;
use crate::source_closure::artifact_model::LeafStatusRecord;

pub(super) fn mapping(
    selected: &Selected<'_>,
    leafs: &[LeafStatusRecord],
) -> Result<GenericInteractionMappingEntry, String> {
    let matches = leafs
        .iter()
        .filter(|leaf| leaf.source_candidate_fingerprint == selected.candidate.identity_fingerprint)
        .collect::<Vec<_>>();
    let [leaf] = matches.as_slice() else {
        return Err("dirty-refresh candidate has no unique canonical projected leaf".into());
    };
    let entry = entry(selected, leaf);
    validation::validate_identity(leaf, &entry, selected.candidate)?;
    validation::validate_semantics(&entry)?;
    Ok(entry)
}

fn entry(selected: &Selected<'_>, leaf: &LeafStatusRecord) -> GenericInteractionMappingEntry {
    let binding = &selected.candidate.requirement_binding;
    let (state_preconditions, kle_opaque_transit) = presentation(selected);
    GenericInteractionMappingEntry {
        source_candidate_fingerprint: selected.candidate.identity_fingerprint.clone(),
        requirement_origin_span: leaf.requirement_origin.span.clone(),
        source_branch_id: binding.branch_id.clone(),
        action_origin_id: "katana:AppAction::UpdateBuffer".into(),
        required_profile_ids: leaf.required_profile_ids.clone(),
        interaction: "text_input".into(),
        visible_path: vec!["Editor".into(), "Document text".into()],
        state_preconditions,
        kuc_component: "EguiTextCommandSurface editor document text input".into(),
        /* WHY: 宣言上の公開APIであり、root guard統合後の本番呼び出し経路を示すものではない。 */
        kle_public_show_signature: STAGED_SHOW_DECLARATION.into(),
        kle_opaque_transit,
        declared_effect_kind: DeclaredEffectKind::InProcessHost,
        semantic_evidence: vec![semantic_evidence(binding)],
    }
}

pub(super) fn presentation(selected: &Selected<'_>) -> (Vec<String>, String) {
    (
        vec![
            "Active editable non-reference document; response.changed() and no image interception"
                .into(),
            selected.outcome.precondition.into(),
        ],
        format!(
            "The staged input crosses the opaque root batch; egui::Context selects the final pass, then the host binds it, forwards it, completes the dirty/revision update, and {}",
            selected.outcome.effect
        ),
    )
}
