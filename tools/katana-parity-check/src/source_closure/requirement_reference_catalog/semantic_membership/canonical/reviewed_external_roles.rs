use super::{RoleEntry, identity};
use crate::source_closure::requirement_reference_catalog::{
    model::FileIdentity,
    semantic_membership::{
        canonical::{
            projection::Target,
            typed_facts::{FactEvidence, TypedFacts, TypedIdentity},
        },
        model::Role,
    },
};

#[path = "reviewed_registry_roles.rs"]
mod registry_roles;

const NO_LOCAL_CANDIDATES: &str =
    "sha256:e96eb768dd8fcdbbf3e0d98db7a11ee469161034a4cf2954d3f9f7830a1564ab";

struct ExternalRole {
    requirement: &'static str,
    row: &'static str,
    occurrence: &'static str,
    definition: &'static str,
    invocation: &'static str,
}

/* WHY: 固定ソースの参照・呼び出しを採用し、動作の証跡は別に検証する。 */
const REVIEWED: &[ExternalRole] = &[
    ExternalRole {
        requirement: "text.editable",
        row: "sha256:69de1f80cdeefef630d0ebb81902cd136b3978fb8cec9aa77df1473e0a32f135",
        occurrence: "sha256:a3c103920472674533a6835cb85172c30f32b87c7768e3414f2a892542b7aaf5",
        definition: "sha256:b3d0f3b31b20fecd9d1dc786d6fc472241d98ad9bd55d4cecc493ffb6b989593",
        invocation: "sha256:5cc8fbd98321edd6a284cd3abb1fc55ca8f83e361949cc64a4f73d52b944fbee",
    },
    ExternalRole {
        requirement: "text.ime-commit",
        row: "sha256:2f6b3c62e284c0b9ed60543f5e8d22849e3c9900acda7cc801f3c60cf7578fe2",
        occurrence: "sha256:5e32c4a595890033da9424913fd3891d987766a3b6dd0be9579083e9259d34ce",
        definition: "sha256:1525596d7863c961b6b219844c44f36bfda99c29e2014e4a62e0a2337b659df3",
        invocation: "sha256:16f390b64f62804508e12d54cece2fa0b92e37eb99e85fbe37aa2d9665baa362",
    },
];

pub(super) fn entries(typed: &TypedFacts) -> Result<Vec<RoleEntry>, String> {
    match (&typed.external_definition, &typed.external_invocation) {
        (FactEvidence::NotCaptured { .. }, FactEvidence::NotCaptured { .. }) => Ok(Vec::new()),
        (
            FactEvidence::Captured { facts: definitions },
            FactEvidence::Captured { facts: invocations },
        ) => captured_entries(definitions, invocations, &typed.construction),
        _ => Err("external review requires matching definition and invocation capture".into()),
    }
}

fn captured_entries(
    definitions: &[TypedIdentity],
    invocations: &[TypedIdentity],
    construction: &FactEvidence<TypedIdentity>,
) -> Result<Vec<RoleEntry>, String> {
    let FactEvidence::Captured {
        facts: constructions,
    } = construction
    else {
        return Err("reviewed registry construction authority is missing".into());
    };
    let mut entries = REVIEWED
        .iter()
        .map(|reviewed| entry(reviewed, definitions, invocations))
        .collect::<Result<Vec<_>, _>>()?;
    entries.extend(registry_roles::definitions(definitions)?);
    entries.extend(registry_roles::constructions(constructions)?);
    Ok(entries)
}

fn entry(
    reviewed: &ExternalRole,
    definitions: &[TypedIdentity],
    invocations: &[TypedIdentity],
) -> Result<RoleEntry, String> {
    let (definition, invocation) = reviewed_facts(reviewed, definitions, invocations)?;
    let file = FileIdentity {
        path: invocation.path.clone(),
        sha256: invocation.file_sha256.clone(),
    };
    Ok(RoleEntry {
        row_identity: reviewed.row.into(),
        requirement_id: reviewed.requirement.into(),
        occurrence_identity: reviewed.occurrence.into(),
        ordinal: invocation.occurrence_ordinal,
        ordered_candidate_set_sha256: NO_LOCAL_CANDIDATES.into(),
        expected_candidates: Vec::new(),
        targets: vec![
            Target::File {
                role: Role::File,
                identity: file,
            },
            typed_target(Role::ExternalDefinition, definition, reviewed.definition),
            typed_target(Role::ExternalInvocation, invocation, reviewed.invocation),
        ],
    })
}

fn reviewed_facts<'a>(
    reviewed: &ExternalRole,
    definitions: &'a [TypedIdentity],
    invocations: &'a [TypedIdentity],
) -> Result<(&'a TypedIdentity, &'a TypedIdentity), String> {
    let identity = (reviewed.row, reviewed.occurrence);
    let definition = exact_fact(
        definitions,
        reviewed.requirement,
        identity,
        reviewed.definition,
    )?;
    let invocation = exact_fact(
        invocations,
        reviewed.requirement,
        identity,
        reviewed.invocation,
    )?;
    Ok((definition, invocation))
}

fn typed_target(role: Role, fact: &TypedIdentity, digest: &str) -> Target {
    Target::Typed {
        role,
        identity: Box::new(fact.clone()),
        identity_sha256: digest.into(),
    }
}

fn exact_fact<'a>(
    facts: &'a [TypedIdentity],
    requirement: &str,
    (row, occurrence): (&str, &str),
    digest: &str,
) -> Result<&'a TypedIdentity, String> {
    let mut matches = facts
        .iter()
        .filter(|fact| fact.row_identity == row && fact.occurrence_identity == occurrence);
    let found = matches
        .next()
        .ok_or_else(|| format!("reviewed external fact unavailable: {requirement}"))?;
    if matches.next().is_some()
        || identity::digest("kle.stage-b.typed-full-identity.v1", found)? != digest
    {
        return Err(format!(
            "reviewed external fact identity differs: {requirement}"
        ));
    }
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claiming_capture_without_the_pinned_facts_cannot_authorize_a_role() {
        let mut facts = TypedFacts {
            anchor: FactEvidence::Captured { facts: Vec::new() },
            enum_variant: FactEvidence::Captured { facts: Vec::new() },
            construction: FactEvidence::Captured { facts: Vec::new() },
            test_declaration: FactEvidence::Captured { facts: Vec::new() },
            external_definition: FactEvidence::NotCaptured {
                reason: String::new(),
            },
            search_routes: Vec::new(),
            external_invocation: FactEvidence::NotCaptured {
                reason: String::new(),
            },
        };
        assert!(matches!(entries(&facts), Ok(entries) if entries.is_empty()));
        facts.external_definition = FactEvidence::Captured { facts: Vec::new() };
        assert!(entries(&facts).is_err());
        facts.external_invocation = FactEvidence::Captured { facts: Vec::new() };
        assert!(entries(&facts).is_err());
    }
}
