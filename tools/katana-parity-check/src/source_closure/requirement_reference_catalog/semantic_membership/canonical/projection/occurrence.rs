use super::super::role_contract::{CheckerRoleContract, RoleEntry};
use super::{
    MemberOccurrence, MembershipState, RequirementRow, Role, Target, TypedFacts, identity,
    validate_target,
};
use crate::source_closure::requirement_reference_catalog::{
    model::{Occurrence, SelectionOutcome},
    semantic_membership::identity::role as candidate_role,
};

pub(super) fn build(
    row: &RequirementRow,
    o: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<(MemberOccurrence, usize), String> {
    let identities = candidate_identities(o)?;
    let mut targets = syntactic_targets(o, &identities)?;
    let (role_targets, consumed_entries, bound) = bind_role_entry(row, o, typed, contract)?;
    if let Some(role_targets) = role_targets {
        targets = role_targets;
    }
    let open = open_obligations(o, bound, &targets);
    Ok((
        MemberOccurrence {
            ordinal: o.ordinal,
            occurrence_identity: identity::digest("kle.stage-b.occurrence-full-identity.v1", o)?,
            ordered_candidate_set_sha256: identity::digest(
                "kle.stage-b.ordered-candidates.v1",
                &o.candidates,
            )?,
            candidate_identities: identities,
            membership_state: membership_state(bound, &targets),
            targets,
            open_obligations: open,
        },
        consumed_entries,
    ))
}

fn validate_entry(
    entry: &RoleEntry,
    row: &RequirementRow,
    o: &Occurrence,
    typed: &TypedFacts,
    candidate_set: &str,
) -> Result<(), String> {
    if entry.ordered_candidate_set_sha256 != candidate_set
        || entry.expected_candidates != o.candidates
    {
        return Err("role contract ordered full candidate identities differ".into());
    }
    for target in &entry.targets {
        validate_target(target, row, o, typed)?;
    }
    let mut target_keys = std::collections::BTreeSet::new();
    for target in &entry.targets {
        if !target_keys.insert(identity::hash(target)?) {
            return Err("duplicate role target identity".into());
        }
    }
    if o.candidates.len() > 1 {
        validate_candidate_coverage(entry, o)?;
    }
    validate_file_set_coverage(entry, o)
}

fn validate_file_set_coverage(entry: &RoleEntry, occurrence: &Occurrence) -> Result<(), String> {
    if occurrence.selection == SelectionOutcome::FileSet
        && occurrence.files.iter().any(|file| {
            !entry.targets.iter().any(|target| {
            matches!(target, Target::File { role: Role::File, identity } if identity == file)
        })
        })
    {
        return Err("file set requires every authenticated member in the reviewed role".into());
    }
    Ok(())
}

fn validate_candidate_coverage(entry: &RoleEntry, o: &Occurrence) -> Result<(), String> {
    for (index, candidate) in o.candidates.iter().enumerate() {
        if !entry.targets.iter().any(|target| {
            matches!(target, Target::Local { candidate_index, role, .. }
            if *candidate_index == index && *role == candidate_role(candidate))
        }) {
            return Err("ambiguous occurrence requires every reviewed signature/implementation candidate role".into());
        }
    }
    Ok(())
}

fn candidate_identities(o: &Occurrence) -> Result<Vec<String>, String> {
    o.candidates
        .iter()
        .map(|candidate| identity::digest("kle.stage-b.local-full-identity.v1", candidate))
        .collect()
}

fn syntactic_targets(o: &Occurrence, identities: &[String]) -> Result<Vec<Target>, String> {
    let mut targets = Vec::new();
    match o.selection {
        SelectionOutcome::FileOnly | SelectionOutcome::FileSet => {
            targets.extend(
                o.authenticated_files()
                    .cloned()
                    .map(|identity| Target::File {
                        role: Role::File,
                        identity,
                    }),
            );
        }
        SelectionOutcome::UniqueSyntacticCandidate if o.candidates.len() == 1 => {
            let candidate = &o.candidates[0];
            targets.push(Target::Local {
                role: candidate_role(candidate),
                candidate_index: 0,
                identity: Box::new(candidate.clone()),
                identity_sha256: identities[0].clone(),
            });
        }
        _ => {}
    }
    Ok(targets)
}

type RoleEntryBinding = (Option<Vec<Target>>, usize, bool);

fn bind_role_entry(
    row: &RequirementRow,
    o: &Occurrence,
    typed: &TypedFacts,
    contract: &CheckerRoleContract,
) -> Result<RoleEntryBinding, String> {
    let occurrence_identity = identity::digest("kle.stage-b.occurrence-full-identity.v1", o)?;
    let candidate_set = identity::digest("kle.stage-b.ordered-candidates.v1", &o.candidates)?;
    let row_identity = identity::digest("kle.stage-b.row-full-identity.v1", row)?;
    let entries = contract
        .entries
        .iter()
        .filter(|entry| {
            entry.requirement_id == row.requirement_id
                && entry.row_identity == row_identity
                && entry.ordinal == o.ordinal
                && entry.occurrence_identity == occurrence_identity
        })
        .collect::<Vec<_>>();
    if entries.len() > 1 {
        return Err("duplicate checker role entry for exact occurrence".into());
    }
    let Some(entry) = entries.first() else {
        return Ok((None, 0, false));
    };
    validate_entry(entry, row, o, typed, &candidate_set)?;
    let targets = entry.targets.clone();
    let bound = !targets.is_empty();
    Ok((Some(targets), 1, bound))
}

fn open_obligations(o: &Occurrence, bound: bool, targets: &[Target]) -> Vec<String> {
    let mut open = vec![
        "reviewed_selection_absent".into(),
        "behavior_and_execution_not_proven".into(),
    ];
    if bound {
        open.retain(|reason| reason != "reviewed_selection_absent");
    }
    if targets.is_empty() {
        open.push("unsupported_missing_or_ambiguous_reference".into());
    }
    if !o.unresolved.is_empty() {
        open.push("v1_unresolved_retained".into());
    }
    open
}

fn membership_state(bound: bool, targets: &[Target]) -> MembershipState {
    if bound {
        MembershipState::RoleContractBound
    } else if targets.is_empty() {
        MembershipState::Open
    } else {
        MembershipState::SourceOnly
    }
}
