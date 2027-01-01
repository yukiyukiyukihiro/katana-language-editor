use std::collections::{BTreeMap, BTreeSet};

use super::super::load::LoadedArtifacts;

pub(super) fn leaf_stage_profiles(loaded: &LoadedArtifacts) -> BTreeSet<(String, String, String)> {
    loaded
        .leaf_manifest
        .leafs
        .iter()
        .flat_map(|leaf| {
            leaf.required_profile_ids.iter().map(move |profile_id| {
                (
                    leaf.leaf_id.clone(),
                    leaf.storybook_stage_id.clone(),
                    profile_id.clone(),
                )
            })
        })
        .collect()
}

pub(super) fn profile_fingerprints(loaded: &LoadedArtifacts) -> BTreeMap<String, String> {
    loaded
        .source_closure
        .profiles
        .iter()
        .map(|profile| (profile.id.clone(), profile.fingerprint.clone()))
        .collect()
}
