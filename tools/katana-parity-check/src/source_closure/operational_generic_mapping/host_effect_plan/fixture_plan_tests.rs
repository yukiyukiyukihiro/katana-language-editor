use super::{OpenFixture, ValidationContext, mapping_for_fixture, partition_stages};

const MINIMUM_PROFILE_LEAF_COUNT: usize = 3;

pub(super) fn build() -> Result<super::super::HostEffectPlan, String> {
    let context = ValidationContext::new()?;
    let fixture = OpenFixture::load(&context)?;
    let profile_id = populated_profile(&fixture)?;
    let mapping = mapping_for_fixture(&fixture, profile_id)?;
    let leafs = mapping.enrich(&fixture.binding, &fixture.branches)?;
    let stages = partition_stages(leafs, &fixture.binding, profile_id)?;
    Ok(super::super::HostEffectPlan {
        schema: "kle.host-effect-plan.v1",
        planned_run_id: "run".into(),
        profile_id: profile_id.into(),
        source_closure_sha256: "source-hash".into(),
        profile_fingerprint: "profile-hash".into(),
        mapping_sha256: "mapping-hash".into(),
        stages,
    })
}

fn populated_profile(fixture: &OpenFixture) -> Result<&'static str, String> {
    let manifest = fixture.manifest()?;
    ["macos-latest", "windows-latest", "ubuntu-latest"]
        .into_iter()
        .find(|id| {
            manifest
                .leafs
                .iter()
                .filter(|leaf| leaf.required_profile_ids.iter().any(|p| p == *id))
                .count()
                >= MINIMUM_PROFILE_LEAF_COUNT
        })
        .ok_or_else(|| "fixture lacks a profile population".into())
}
