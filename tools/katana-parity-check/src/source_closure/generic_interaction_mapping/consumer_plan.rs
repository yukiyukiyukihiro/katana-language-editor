use super::{
    BranchCatalogArtifact, CanonicalLeafBindingEvidence, ConsumerArtifactPlan,
    ConsumerArtifactStage, ConsumerPlanProvenance, DeclaredEffectKind, GenericInteractionMapping,
    LeafStatusRecord, validation,
};

impl GenericInteractionMapping {
    pub(crate) fn consumer_plan(
        &self,
        evidence: &CanonicalLeafBindingEvidence,
        branches: &BranchCatalogArtifact,
        profile_id: &str,
        provenance: ConsumerPlanProvenance,
    ) -> Result<ConsumerArtifactPlan, String> {
        if !super::super::operational_cli::PROFILE_IDS.contains(&profile_id) {
            return Err(format!("unsupported consumer plan profile: {profile_id}"));
        }
        if !provenance.is_valid() {
            return Err("invalid consumer plan provenance".into());
        }
        let leafs = self.enrich(evidence, branches)?;
        let stages = self.plan_stages(leafs, profile_id)?;
        if stages.is_empty() {
            return Err("consumer plan has no retained UI source leaves for profile".into());
        }
        Ok(ConsumerArtifactPlan {
            schema: "kle.consumer-artifact-plan.v1",
            provenance,
            profile_id: profile_id.to_owned(),
            stages,
        })
    }

    pub(super) fn plan_stages(
        &self,
        leafs: Vec<LeafStatusRecord>,
        profile_id: &str,
    ) -> Result<Vec<ConsumerArtifactStage>, String> {
        let entries = validation::index_entries(self)?;
        leafs
            .into_iter()
            .filter(|leaf| {
                leaf.declared_effect_kind == DeclaredEffectKind::KucRetainedUi.as_str()
                    && leaf.required_profile_ids.iter().any(|id| id == profile_id)
            })
            .map(|leaf| {
                let entry = entries
                    .get(leaf.source_candidate_fingerprint.as_str())
                    .ok_or_else(|| "validated consumer plan candidate is missing".to_string())?;
                Ok(ConsumerArtifactStage {
                    leaf_id: leaf.leaf_id,
                    interaction: entry.interaction.clone(),
                })
            })
            .collect()
    }
}
