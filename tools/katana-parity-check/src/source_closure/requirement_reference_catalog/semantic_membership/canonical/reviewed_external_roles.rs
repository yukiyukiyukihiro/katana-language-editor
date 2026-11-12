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
    file_reference: bool,
}

/* WHY: 固定ソースの参照・呼び出しを採用し、動作の証跡は別に検証する。 */
const REVIEWED: &[ExternalRole] = &[
    ExternalRole {
        requirement: "text.editable",
        row: "sha256:69de1f80cdeefef630d0ebb81902cd136b3978fb8cec9aa77df1473e0a32f135",
        occurrence: "sha256:a3c103920472674533a6835cb85172c30f32b87c7768e3414f2a892542b7aaf5",
        definition: "sha256:b3d0f3b31b20fecd9d1dc786d6fc472241d98ad9bd55d4cecc493ffb6b989593",
        invocation: "sha256:5cc8fbd98321edd6a284cd3abb1fc55ca8f83e361949cc64a4f73d52b944fbee",
        file_reference: true,
    },
    ExternalRole {
        requirement: "text.ime-commit",
        row: "sha256:2f6b3c62e284c0b9ed60543f5e8d22849e3c9900acda7cc801f3c60cf7578fe2",
        occurrence: "sha256:5e32c4a595890033da9424913fd3891d987766a3b6dd0be9579083e9259d34ce",
        definition: "sha256:1525596d7863c961b6b219844c44f36bfda99c29e2014e4a62e0a2337b659df3",
        invocation: "sha256:16f390b64f62804508e12d54cece2fa0b92e37eb99e85fbe37aa2d9665baa362",
        file_reference: true,
    },
    ExternalRole {
        requirement: "text.cursor-navigation-family",
        row: "sha256:98befbccf5ae070105327ed9f403e3a1b1825ffa8b1cd8f40fc68a8b3dcea83a",
        occurrence: "sha256:35874a99b97691a777356dab2e1cd2766c03c89ecf2e1e14c50974b56245af2c",
        definition: "sha256:b5df5e3f683d0919ae90096a816daab015a3e8e144a55f2a958373525fd67d1e",
        invocation: "sha256:65e8aa662207b956d8c8c6d35b3154398d7f3e0c653363d72eb21f22bdc65e1c",
        file_reference: false,
    },
    ExternalRole {
        requirement: "text.tab-not-editor-indent",
        row: "sha256:705a45b7d8bab67d436075f94f3bf9d42988c174df161643ce9200997cfb9205",
        occurrence: "sha256:26b177826b036f2525641d93b6ca5bce8d0d0f2adb8f88cb8058aec009a151e1",
        definition: "sha256:c3aba3c3cca42fafb4c8b087ea3d721033fe4f896e71e2ad16b2fb23bca7bb02",
        invocation: "sha256:388271bb914e59037235f70d63b477631e5fdb68f5fbd24b584caadb2464dfc6",
        file_reference: false,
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
    Ok(RoleEntry {
        row_identity: reviewed.row.into(),
        requirement_id: reviewed.requirement.into(),
        occurrence_identity: reviewed.occurrence.into(),
        ordinal: invocation.occurrence_ordinal,
        ordered_candidate_set_sha256: NO_LOCAL_CANDIDATES.into(),
        expected_candidates: Vec::new(),
        targets: invocation_targets(reviewed, definition, invocation),
    })
}

fn invocation_targets(
    reviewed: &ExternalRole,
    definition: &TypedIdentity,
    invocation: &TypedIdentity,
) -> Vec<Target> {
    let mut targets = Vec::new();
    if reviewed.file_reference {
        targets.push(Target::File {
            role: Role::File,
            identity: FileIdentity {
                path: invocation.path.clone(),
                sha256: invocation.file_sha256.clone(),
            },
        });
    }
    targets.extend([
        typed_target(Role::ExternalDefinition, definition, reviewed.definition),
        typed_target(Role::ExternalInvocation, invocation, reviewed.invocation),
    ]);
    targets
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
            replace_route_source_tree_sha256: None,
            dirty_status_source: Vec::new(),
            activity_status_source: Vec::new(),
            toc_scroll_source: Vec::new(),
            breadcrumb_source: Vec::new(),
            document_navigation_source: Vec::new(),
            command_dispatch_source_sha256: None,
            cursor_entry_source: Vec::new(),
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
