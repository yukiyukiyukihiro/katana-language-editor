use super::super::typed_facts::FactEvidence;
use super::{RequirementRow, Role, Target, TypedFacts, identity};

pub(super) fn validate_target(
    target: &Target,
    row: &RequirementRow,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
    typed: &TypedFacts,
) -> Result<(), String> {
    match target {
        Target::File {
            role,
            identity: file,
        } => validate_file(role, file, occurrence),
        Target::LineRange { role, identity } => validate_line_range(role, identity, occurrence),
        Target::Local {
            role,
            candidate_index,
            identity: candidate,
            identity_sha256,
        } => validate_local(
            role,
            *candidate_index,
            candidate,
            identity_sha256,
            occurrence,
        ),
        _ => validate_context_target(target, row, occurrence, typed),
    }
}

fn validate_context_target(
    target: &Target,
    row: &RequirementRow,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
    typed: &TypedFacts,
) -> Result<(), String> {
    match target {
        Target::SearchActionRoute {
            role,
            identity,
            identity_sha256,
        } => super::super::search_routes::validate_target(
            *role,
            identity,
            identity_sha256,
            row,
            occurrence,
            &typed.search_routes,
        ),
        Target::Typed {
            role,
            identity: target,
            identity_sha256,
        } => validate_typed(role, target, identity_sha256, row, occurrence, typed),
        _ => Err("context target requires typed source evidence".into()),
    }
}

fn validate_file(
    role: &Role,
    file: &crate::source_closure::requirement_reference_catalog::model::FileIdentity,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
) -> Result<(), String> {
    if *role != Role::File
        || !occurrence
            .authenticated_files()
            .any(|identity| identity == file)
    {
        return Err("file role target differs from authenticated occurrence".into());
    }
    Ok(())
}

fn validate_line_range(
    role: &Role,
    range: &crate::source_closure::requirement_reference_catalog::model::FileLineRangeIdentity,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
) -> Result<(), String> {
    if *role != Role::SourceLineRange
        || occurrence.line_range.as_ref() != Some(range)
        || occurrence.file.as_ref() != Some(&range.file)
    {
        return Err("line range target differs from authenticated occurrence".into());
    }
    Ok(())
}

fn validate_local(
    role: &Role,
    candidate_index: usize,
    candidate: &crate::source_closure::requirement_reference_catalog::model::Candidate,
    identity_sha256: &str,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
) -> Result<(), String> {
    let expected = occurrence
        .candidates
        .get(candidate_index)
        .ok_or("local role candidate index absent")?;
    if expected != candidate
        || *role != crate::source_closure::requirement_reference_catalog::semantic_membership::identity::role(expected)
        || identity_sha256 != identity::digest("kle.stage-b.local-full-identity.v1", expected)?
    {
        return Err("local role/kind/full identity mismatch".into());
    }
    Ok(())
}

fn validate_typed(
    role: &Role,
    target: &crate::source_closure::requirement_reference_catalog::semantic_membership::canonical::typed_facts::TypedIdentity,
    identity_sha256: &str,
    row: &RequirementRow,
    occurrence: &crate::source_closure::requirement_reference_catalog::model::Occurrence,
    typed: &TypedFacts,
) -> Result<(), String> {
    let evidence = role_evidence(role, typed)?;
    let FactEvidence::Captured { facts } = evidence else {
        return Err("typed role authority not captured".into());
    };
    let belongs_to_occurrence = target.row_identity
        == identity::digest("kle.stage-b.row-full-identity.v1", row)?
        && target.occurrence_identity
            == identity::digest("kle.stage-b.occurrence-full-identity.v1", occurrence)?
        && target.occurrence_ordinal == occurrence.ordinal;
    let identity_matches =
        identity_sha256 == identity::digest("kle.stage-b.typed-full-identity.v1", target)?;
    let fact_is_authenticated = facts
        .iter()
        .map(identity::canonical)
        .collect::<Result<Vec<_>, _>>()?
        .contains(&identity::canonical(target)?);
    if !belongs_to_occurrence || !identity_matches || !fact_is_authenticated {
        return Err("typed role full syntax/context identity mismatch".into());
    }
    Ok(())
}

fn role_evidence<'a>(
    role: &Role,
    typed: &'a TypedFacts,
) -> Result<&'a FactEvidence<super::super::typed_facts::TypedIdentity>, String> {
    let evidence = match role {
        Role::EnumVariant => &typed.enum_variant,
        Role::DataConstruction => &typed.construction,
        Role::TestDeclaration => &typed.test_declaration,
        Role::ExternalDefinition => &typed.external_definition,
        Role::ExternalInvocation => &typed.external_invocation,
        _ => return Err("typed identity cannot stand in for a file/local declaration role".into()),
    };
    Ok(evidence)
}
