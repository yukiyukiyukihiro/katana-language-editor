use super::*;

pub(super) fn assert_candidate(
    catalog: &CanonicalMembershipCatalog,
    row: &RequirementRow,
    occurrence: &Occurrence,
    candidate_index: usize,
    candidate: &Candidate,
) -> Result<(), String> {
    let role = super::super::super::super::identity::role(candidate);
    let mut target = Target::Local {
        role,
        candidate_index,
        identity: Box::new(candidate.clone()),
        identity_sha256: identity::digest("kle.stage-b.local-full-identity.v1", candidate)?,
    };
    validate_target(&target, row, occurrence, &catalog.typed_facts)?;
    if let Target::Local { role: changed, .. } = &mut target {
        *changed = if role == Role::Signature {
            Role::Implementation
        } else {
            Role::Signature
        };
    }
    assert!(validate_target(&target, row, occurrence, &catalog.typed_facts).is_err());
    if let Target::Local {
        role: changed,
        identity: changed_identity,
        ..
    } = &mut target
    {
        *changed = role;
        changed_identity.owner_paths.clear();
    }
    assert!(validate_target(&target, row, occurrence, &catalog.typed_facts).is_err());
    Ok(())
}
