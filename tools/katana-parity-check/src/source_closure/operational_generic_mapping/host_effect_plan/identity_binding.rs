use super::plan_wire::HostEffectPlan;

/* WHY: 生成元の認証は識別情報の一致と別の検査にする。 */
pub(super) struct Identity<'a> {
    pub(super) run_id: &'a str,
    pub(super) profile_id: &'a str,
    pub(super) profile_fingerprint: &'a str,
    pub(super) source_closure_sha256: &'a str,
    pub(super) mapping_sha256: &'a str,
    pub(super) leaf_id: &'a str,
    pub(super) source_candidate_fingerprint: &'a str,
}

pub(super) fn validate(plan: &HostEffectPlan, identity: &Identity<'_>) -> Result<(), String> {
    let stages = plan.stages.in_process_host.iter().map(|stage| {
        (
            stage.leaf_id.as_str(),
            stage.source_candidate_fingerprint.as_str(),
            stage.effect_kind.as_str(),
        )
    });
    validate_identity(
        (
            &plan.planned_run_id,
            &plan.profile_id,
            &plan.profile_fingerprint,
            &plan.source_closure_sha256,
            &plan.mapping_sha256,
        ),
        stages,
        identity,
    )
}

fn validate_identity<'a>(
    plan: (&str, &str, &str, &str, &str),
    stages: impl Iterator<Item = (&'a str, &'a str, &'a str)>,
    identity: &Identity<'_>,
) -> Result<(), String> {
    if plan
        != (
            identity.run_id,
            identity.profile_id,
            identity.profile_fingerprint,
            identity.source_closure_sha256,
            identity.mapping_sha256,
        )
    {
        return Err("host effect identity does not match plan".into());
    }
    let matches = stages
        .filter(|(leaf, _, _)| *leaf == identity.leaf_id)
        .collect::<Vec<_>>();
    if !matches!(matches.as_slice(), [(leaf, candidate, "in_process_host_effect")] if *leaf == identity.leaf_id && *candidate == identity.source_candidate_fingerprint)
    {
        return Err("host effect identity does not match a unique in-process stage".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{Identity, validate_identity};

    fn identity() -> Identity<'static> {
        Identity {
            run_id: "run",
            profile_id: "profile",
            profile_fingerprint: "profile-hash",
            source_closure_sha256: "source-hash",
            mapping_sha256: "mapping-hash",
            leaf_id: "leaf",
            source_candidate_fingerprint: "candidate",
        }
    }

    fn check(value: &Identity<'_>, stages: &[(&str, &str, &str)]) -> Result<(), String> {
        validate_identity(
            (
                "run",
                "profile",
                "profile-hash",
                "source-hash",
                "mapping-hash",
            ),
            stages.iter().copied(),
            value,
        )
    }

    #[test]
    fn matches_exact_plan_and_unique_stage() {
        assert!(
            check(
                &identity(),
                &[("leaf", "candidate", "in_process_host_effect")]
            )
            .is_ok()
        );
    }

    #[test]
    fn rejects_each_plan_and_leaf_mismatch() {
        for change in [
            |i: &mut Identity<'_>| i.run_id = "other",
            |i: &mut Identity<'_>| i.profile_id = "other",
            |i: &mut Identity<'_>| i.profile_fingerprint = "other",
            |i: &mut Identity<'_>| i.source_closure_sha256 = "other",
            |i: &mut Identity<'_>| i.mapping_sha256 = "other",
            |i: &mut Identity<'_>| i.leaf_id = "other",
            |i: &mut Identity<'_>| i.source_candidate_fingerprint = "other",
        ] {
            let mut value = identity();
            change(&mut value);
            assert!(check(&value, &[("leaf", "candidate", "in_process_host_effect")]).is_err());
        }
    }

    #[test]
    fn rejects_missing_duplicate_and_wrong_kind_stages() {
        for stages in [
            vec![],
            vec![("leaf", "candidate", "native_external_host_effect")],
            vec![
                ("leaf", "candidate", "in_process_host_effect"),
                ("leaf", "other", "in_process_host_effect"),
            ],
        ] {
            assert!(check(&identity(), &stages).is_err());
        }
    }
}
